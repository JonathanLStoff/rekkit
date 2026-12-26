//! The Lua machine. It runs a program a counted number of instructions at a time and can stop between any two, so a
//! program that never ends costs its budget and no more. Every coroutine keeps its own stack and frames; a call from
//! Lua to Lua, through `pcall` or a metamethod uses no Rust stack and may yield.

use super::code::{Capture, Op, Proto, OPEN};
use super::lib;
use super::value::{s, Closure, Heap, Str, Table, Value};
use super::{compile, parse};
use std::sync::Arc;

/// The first number of the host's functions; those below are the machine's own (`lib`).
pub const HOST: u32 = 1000;
const MAX_FRAMES: usize = 8_000;
const MAX_STACK: usize = 400_000;
/// Callbacks of `table.sort` and `string.gsub` inside each other, which do use the Rust stack.
const MAX_NEST: u32 = 20;
/// Coroutines that resume each other in a chain.
const MAX_CHAIN: u32 = 1_000;
/// Instructions one such callback may take in all: it cannot be paused.
const NEST_BUDGET: i64 = 2_000_000;

/// A thrown Lua value.
#[derive(Debug, Clone)]
pub struct Raise(pub Value);

pub type Res<T> = Result<T, Raise>;

/// What the program may reach outside the machine.
pub trait Host {
    /// Runs the host's function `id` (from `HOST` on).
    fn call(&mut self, vm: &mut Vm, id: u32, args: Vec<Value>) -> Res<Vec<Value>>;
}

/// What a function of the machine asks for.
pub enum Act {
    Values(Vec<Value>),
    /// Its result is what this call gives.
    Call(Value, Vec<Value>),
    Pcall(Value, Vec<Value>),
    Xpcall(Value, Value),
    Resume(u32, Vec<Value>),
    Yield(Vec<Value>),
}

/// Why the machine stopped.
#[derive(Debug)]
pub enum Exit {
    /// The program yielded and waits for the next `resume`.
    Yield(Vec<Value>),
    Done(Vec<Value>),
    Failed(Value),
    /// The budget is used up: call `run` again to go on.
    Paused,
    /// A callback finished (inside the machine only).
    Nested(Vec<Value>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Suspended,
    Running,
    Normal,
    Dead,
}

#[derive(Debug)]
struct Call {
    proto: Arc<Proto>,
    func: u32,
    pc: usize,
    base: usize,
    varargs: Vec<Value>,
    at: usize,
    rets: u16,
}

/// What becomes of a call's results before they reach the caller.
#[derive(Debug)]
enum Mark {
    /// The test of a comparison, turned round when true.
    Test(bool),
    /// The end of `a..b..c`: this many parts still stand below the result.
    Concat(u16),
    Pcall,
    Xpcall(Value),
    /// The error handler of an xpcall ran.
    Handled,
    /// A callback of the machine's own function.
    Nested,
}

#[derive(Debug)]
enum Frame {
    Lua(Call),
    Mark { mark: Mark, at: usize, rets: u16 },
}

#[derive(Debug, Default)]
pub struct Thread {
    pub stack: Vec<Value>,
    frames: Vec<Frame>,
    pub status: Status,
    /// Who resumed it.
    parent: Option<u32>,
    /// Where the values of the next resume go; for a parent, those of the coroutine it resumed.
    wait: (usize, u16),
    /// The function a new coroutine starts with.
    body: Value,
}

impl Thread {
    pub fn new(body: Value) -> Self {
        Self {
            body,
            wait: (0, OPEN),
            ..Self::default()
        }
    }

    pub fn roots(&self, out: &mut Vec<Value>) {
        out.extend(self.stack.iter().cloned());
        out.push(self.body.clone());
        out.extend(self.parent.map(Value::Thread));
        for frame in &self.frames {
            match frame {
                Frame::Lua(call) => {
                    out.push(Value::Func(call.func));
                    out.extend(call.varargs.iter().cloned());
                }
                Frame::Mark {
                    mark: Mark::Xpcall(handler),
                    ..
                } => out.push(handler.clone()),
                Frame::Mark { .. } => {}
            }
        }
    }
}

pub struct Vm {
    pub heap: Heap,
    pub globals: u32,
    /// The metatable of strings.
    strings: Option<u32>,
    cur: Thread,
    cur_id: u32,
    chain: u32,
    budget: i64,
    nest: u32,
    /// Bytes a program may hold; more is "not enough memory".
    pub max_bytes: usize,
    /// An error to throw at the next instruction.
    interrupt: Option<String>,
    pub(super) random: u64,
}

/// What an index leads to.
enum Got {
    Value(Value),
    Call(Value, Value),
}

impl Vm {
    /// A machine with the standard functions and no program.
    pub fn new(max_bytes: usize) -> Self {
        let mut heap = Heap::default();
        let globals = heap.tables.add(Table::default());
        let mut vm = Self {
            heap,
            globals,
            strings: None,
            cur: Thread::default(),
            cur_id: 0,
            chain: 0,
            budget: 0,
            nest: 0,
            max_bytes,
            interrupt: None,
            random: 0x2545_f491_4f6c_dd1d,
        };
        vm.cur_id = vm.heap.threads.add(Thread::default());
        lib::install(&mut vm);
        let string = vm.global("string");
        if let Value::Table(string) = string {
            let meta = vm.new_table([("__index", Value::Table(string))]);
            if let Value::Table(meta) = meta {
                vm.strings = Some(meta);
            }
        }
        vm
    }

    /// A placeholder without functions.
    pub fn empty() -> Self {
        Self {
            heap: Heap::default(),
            globals: 0,
            strings: None,
            cur: Thread::default(),
            cur_id: 0,
            chain: 0,
            budget: 0,
            nest: 0,
            max_bytes: 0,
            interrupt: None,
            random: 1,
        }
    }

    /// Instructions left of the last budget.
    pub fn left(&self) -> i64 {
        self.budget
    }

    pub fn global(&self, name: &str) -> Value {
        self.heap.tables.at(self.globals).get_str(name)
    }

    pub fn set_global(&mut self, name: &str, value: Value) {
        self.heap.tables.at_mut(self.globals).set(s(name), value);
    }

    pub fn new_table<const N: usize>(&mut self, entries: [(&str, Value); N]) -> Value {
        let mut table = Table::default();
        for (key, value) in entries {
            table.set(s(key), value);
        }
        self.heap.table(table)
    }

    pub fn new_list(&mut self, list: Vec<Value>) -> Value {
        self.heap.fresh += list.len() * 24;
        self.heap.table(Table::from_list(list))
    }

    /// Compiles a chunk to a function whose globals are the machine's.
    pub fn load(&mut self, source: &[u8], name: &str) -> Result<Value, String> {
        let short = name.trim_start_matches(['@', '=']);
        let func = parse::parse(source, name)?;
        let proto = compile::compile(&func, &short.into())?;
        self.heap.fresh += proto.code.len() * 12 + source.len();
        Ok(Value::Func(self.heap.funcs.add(Closure {
            proto: Arc::new(proto),
            ups: Arc::new([]),
            env: self.globals,
        })))
    }

    /// Makes `func` the program; the first `resume` starts it.
    pub fn start(&mut self, func: Value) {
        self.cur = Thread::new(func);
        self.cur.status = Status::Running;
    }

    /// Goes on with the program: it gets `args` as its arguments or as what its yield returns.
    pub fn resume(&mut self, host: &mut dyn Host, args: Vec<Value>, budget: i64) -> Exit {
        let body = std::mem::take(&mut self.cur.body);
        self.budget = budget;
        let begun = if body.is_nil() {
            let (at, rets) = self.cur.wait;
            self.deliver(at, rets, args)
        } else {
            self.begin(host, body, args, 0, OPEN)
        };
        match begun {
            Ok(Some(exit)) => exit,
            Ok(None) => self.go(host),
            Err(raise) => match self.throw(host, raise) {
                Ok(None) => self.go(host),
                Ok(Some(exit)) => exit,
                Err(Raise(value)) => Exit::Failed(value),
            },
        }
    }

    /// Goes on after `Paused`.
    pub fn run(&mut self, host: &mut dyn Host, budget: i64) -> Exit {
        self.budget = budget;
        self.go(host)
    }

    /// Throws `message` in the running program at its next instruction.
    pub fn interrupt(&mut self, message: &str) {
        self.interrupt = Some(message.into());
    }

    fn go(&mut self, host: &mut dyn Host) -> Exit {
        loop {
            match self.steps(host) {
                Ok(exit) => return exit,
                Err(raise) => match self.throw(host, raise) {
                    Ok(None) => {}
                    Ok(Some(exit)) => return exit,
                    Err(Raise(value)) => return Exit::Failed(value),
                },
            }
        }
    }

    /// An error with the place of the Lua code that runs, as every error of the machine has.
    pub fn error<T>(&self, message: impl AsRef<str>) -> Res<T> {
        Err(self.raise(message))
    }

    pub fn raise(&self, message: impl AsRef<str>) -> Raise {
        let place = self.place(1).map(|p| p + ": ").unwrap_or_default();
        Raise(s(&(place + message.as_ref())))
    }

    /// `source:line` of the Lua function `level` calls up; the machine's own Lua code does not count.
    pub fn place(&self, level: usize) -> Option<String> {
        let call = self.lua_calls().nth(level.checked_sub(1)?)?;
        let line = call.proto.lines.get(call.pc.saturating_sub(1))?;
        Some(format!("{}:{line}", call.proto.source))
    }

    fn lua_calls(&self) -> impl Iterator<Item = &Call> {
        self.cur.frames.iter().rev().filter_map(|f| match f {
            Frame::Lua(call) if &*call.proto.source != lib::SOURCE => Some(call),
            _ => None,
        })
    }

    /// The function `level` calls up.
    pub fn func_at(&self, level: usize) -> Option<u32> {
        Some(self.lua_calls().nth(level.checked_sub(1)?)?.func)
    }

    /// Counts work a function of the machine did besides instructions.
    pub fn charge(&mut self, work: usize) {
        self.budget -= work as i64;
    }

    pub fn running(&self) -> Option<u32> {
        (self.chain > 0).then_some(self.cur_id)
    }

    pub fn status(&self, thread: u32) -> Status {
        if thread == self.cur_id {
            Status::Running
        } else {
            self.heap.threads.at(thread).status
        }
    }

    pub fn meta_of(&self, value: &Value) -> Option<u32> {
        match value {
            Value::Table(t) => self.heap.tables.at(*t).meta,
            Value::Str(_) => self.strings,
            _ => None,
        }
    }

    pub fn meta(&self, value: &Value, event: &str) -> Value {
        match self.meta_of(value) {
            Some(meta) => self.heap.tables.at(meta).get_str(event),
            None => Value::Nil,
        }
    }

    /// Refuses `bytes` more than the program may hold.
    pub fn need(&self, bytes: usize) -> Res<()> {
        if self.heap.live + self.heap.fresh + bytes > self.max_bytes.saturating_mul(2)
            || bytes > self.max_bytes
        {
            return self.error("not enough memory");
        }
        Ok(())
    }

    fn collect(&mut self) -> Res<()> {
        let mut roots = vec![Value::Table(self.globals), Value::Thread(self.cur_id)];
        roots.extend(self.strings.map(Value::Table));
        self.cur.roots(&mut roots);
        self.budget -= 200 + (self.heap.live / 64) as i64;
        self.heap.collect(roots);
        if self.heap.live > self.max_bytes {
            return self.error("not enough memory");
        }
        Ok(())
    }

    /// Hands a call's results to who waits for them. Some: the machine stops.
    fn deliver(
        &mut self,
        mut at: usize,
        mut rets: u16,
        mut values: Vec<Value>,
    ) -> Res<Option<Exit>> {
        loop {
            if !matches!(self.cur.frames.last(), Some(Frame::Mark { .. })) {
                break;
            }
            let Some(Frame::Mark {
                mark,
                at: to,
                rets: want,
            }) = self.cur.frames.pop()
            else {
                break;
            };
            self.cur.stack.truncate(to);
            (at, rets) = (to, want);
            match mark {
                Mark::Test(not) => {
                    let yes = values.first().is_some_and(Value::truthy);
                    values = vec![Value::Bool(yes != not)];
                }
                Mark::Concat(parts) => {
                    self.cur
                        .stack
                        .push(values.into_iter().next().unwrap_or_default());
                    // Goes on with the parts below; its own result lands at the same place.
                    return self.concat(parts + 1);
                }
                Mark::Pcall | Mark::Xpcall(_) => values.insert(0, Value::Bool(true)),
                Mark::Handled => {
                    values.truncate(1);
                    values.insert(0, Value::Bool(false));
                }
                Mark::Nested => return Ok(Some(Exit::Nested(values))),
            }
        }
        if self.cur.frames.is_empty() {
            return self.finish(Ok(values));
        }
        self.cur.stack.truncate(at);
        if rets != OPEN {
            values.resize(rets as usize, Value::Nil);
        }
        self.cur.stack.append(&mut values);
        Ok(None)
    }

    /// The running coroutine ended.
    fn finish(&mut self, result: Result<Vec<Value>, Value>) -> Res<Option<Exit>> {
        self.cur.status = Status::Dead;
        self.cur.stack = Vec::new();
        let Some(parent) = self.cur.parent.take() else {
            return Ok(Some(match result {
                Ok(values) => Exit::Done(values),
                Err(value) => Exit::Failed(value),
            }));
        };
        self.switch(parent);
        self.chain -= 1;
        let (at, rets) = self.cur.wait;
        let values = match result {
            Ok(mut values) => {
                values.insert(0, Value::Bool(true));
                values
            }
            Err(value) => vec![Value::Bool(false), value],
        };
        self.deliver(at, rets, values)
    }

    /// Makes another coroutine the running one.
    fn switch(&mut self, to: u32) {
        let next = std::mem::take(self.heap.threads.at_mut(to));
        let old = std::mem::replace(&mut self.cur, next);
        *self.heap.threads.at_mut(self.cur_id) = old;
        self.cur_id = to;
        self.cur.status = Status::Running;
    }

    /// Unwinds to the innermost `pcall`. Err: a callback's caller gets it.
    fn throw(&mut self, host: &mut dyn Host, raise: Raise) -> Res<Option<Exit>> {
        let mut error = raise.0;
        loop {
            match self.cur.frames.pop() {
                Some(Frame::Lua(_)) => {}
                Some(Frame::Mark { mark, at, rets }) => {
                    self.cur.stack.truncate(at);
                    let next = match mark {
                        Mark::Pcall => self.deliver(at, rets, vec![Value::Bool(false), error]),
                        Mark::Handled => self.deliver(
                            at,
                            rets,
                            vec![Value::Bool(false), s("error in error handling")],
                        ),
                        Mark::Xpcall(handler) => {
                            self.cur.frames.push(Frame::Mark {
                                mark: Mark::Handled,
                                at,
                                rets,
                            });
                            self.begin(host, handler, vec![error], at, OPEN)
                        }
                        Mark::Nested => return Err(Raise(error)),
                        Mark::Test(_) | Mark::Concat(_) => continue,
                    };
                    match next {
                        Err(raise) => error = raise.0,
                        done => return done,
                    }
                }
                None => match self.finish(Err(error)) {
                    Err(raise) => error = raise.0,
                    done => return done,
                },
            }
        }
    }

    /// Calls `func`; its results go to `at` in the running stack.
    fn begin(
        &mut self,
        host: &mut dyn Host,
        mut func: Value,
        mut args: Vec<Value>,
        at: usize,
        rets: u16,
    ) -> Res<Option<Exit>> {
        for _ in 0..100 {
            let act = match func {
                Value::Func(id) => {
                    self.enter(id, args, at, rets)?;
                    return Ok(None);
                }
                Value::Native(id) if id >= HOST => Act::Values(host.call(self, id, args)?),
                Value::Native(id) => lib::call(self, host, id, args)?,
                other => {
                    let handler = self.meta(&other, "__call");
                    if handler.is_nil() {
                        return self.error(format!("attempt to call {}", other.type_name()));
                    }
                    args.insert(0, other);
                    func = handler;
                    continue;
                }
            };
            match act {
                Act::Values(values) => return self.deliver(at, rets, values),
                Act::Call(next, next_args) => (func, args) = (next, next_args),
                Act::Pcall(body, body_args) => {
                    self.mark(Mark::Pcall, at, rets)?;
                    (func, args) = (body, body_args);
                }
                Act::Xpcall(body, handler) => {
                    self.mark(Mark::Xpcall(handler), at, rets)?;
                    (func, args) = (body, Vec::new());
                }
                Act::Resume(thread, values) => {
                    return self.resume_thread(host, thread, values, at, rets)
                }
                Act::Yield(values) => return self.yield_now(values, at, rets),
            }
        }
        self.error("stack overflow")
    }

    fn mark(&mut self, mark: Mark, at: usize, rets: u16) -> Res<()> {
        if self.cur.frames.len() >= MAX_FRAMES {
            return self.error("stack overflow");
        }
        self.cur.frames.push(Frame::Mark { mark, at, rets });
        Ok(())
    }

    fn enter(&mut self, id: u32, mut args: Vec<Value>, at: usize, rets: u16) -> Res<()> {
        let proto = self.heap.funcs.at(id).proto.clone();
        if self.cur.frames.len() >= MAX_FRAMES || self.cur.stack.len() > MAX_STACK {
            return self.error("stack overflow");
        }
        let params = proto.params as usize;
        let varargs = if proto.vararg && args.len() > params {
            args.split_off(params)
        } else {
            Vec::new()
        };
        args.resize(params.max(proto.slots as usize), Value::Nil);
        for extra in args.iter_mut().skip(params) {
            *extra = Value::Nil;
        }
        let base = self.cur.stack.len();
        self.cur.stack.append(&mut args);
        self.cur.frames.push(Frame::Lua(Call {
            proto,
            func: id,
            pc: 0,
            base,
            varargs,
            at,
            rets,
        }));
        Ok(())
    }

    fn resume_thread(
        &mut self,
        host: &mut dyn Host,
        thread: u32,
        args: Vec<Value>,
        at: usize,
        rets: u16,
    ) -> Res<Option<Exit>> {
        let refuse = match self.status(thread) {
            Status::Suspended if self.chain < MAX_CHAIN => None,
            Status::Suspended => Some("stack overflow".to_string()),
            Status::Running => Some("cannot resume running coroutine".into()),
            Status::Normal => Some("cannot resume normal coroutine".into()),
            Status::Dead => Some("cannot resume dead coroutine".into()),
        };
        if let Some(why) = refuse {
            return self.deliver(at, rets, vec![Value::Bool(false), s(&why)]);
        }
        // The stacks left behind count as memory.
        self.heap.fresh += self.cur.stack.len() * 24;
        self.cur.wait = (at, rets);
        self.cur.status = Status::Normal;
        let parent = self.cur_id;
        self.switch(thread);
        self.chain += 1;
        self.cur.parent = Some(parent);
        let body = std::mem::take(&mut self.cur.body);
        if body.is_nil() {
            let (at, rets) = self.cur.wait;
            return self.deliver(at, rets, args);
        }
        // An error of a first call that is no Lua function belongs to the coroutine, which has no frame yet:
        // `throw` finds none and ends it.
        self.begin(host, body, args, 0, OPEN)
    }

    fn yield_now(&mut self, mut values: Vec<Value>, at: usize, rets: u16) -> Res<Option<Exit>> {
        let nested = |f: &Frame| {
            matches!(
                f,
                Frame::Mark {
                    mark: Mark::Nested,
                    ..
                }
            )
        };
        if self.nest > 0 && self.cur.frames.iter().any(nested) {
            return self.error("attempt to yield across metamethod/C-call boundary");
        }
        self.cur.wait = (at, rets);
        let Some(parent) = self.cur.parent.take() else {
            if self.nest > 0 {
                return self.error("attempt to yield across metamethod/C-call boundary");
            }
            return Ok(Some(Exit::Yield(values)));
        };
        self.cur.status = Status::Suspended;
        self.switch(parent);
        self.chain -= 1;
        values.insert(0, Value::Bool(true));
        let (at, rets) = self.cur.wait;
        self.deliver(at, rets, values)
    }

    /// Calls back from a function of the machine and waits for the result. Such a call cannot yield or be paused.
    pub fn call_now(
        &mut self,
        host: &mut dyn Host,
        func: Value,
        args: Vec<Value>,
    ) -> Res<Vec<Value>> {
        if self.nest >= MAX_NEST {
            return self.error("stack overflow");
        }
        let at = self.cur.stack.len();
        self.mark(Mark::Nested, at, OPEN)?;
        self.nest += 1;
        let outside = self.budget;
        if self.nest == 1 {
            self.budget = NEST_BUDGET;
        }
        let result = self.nested(host, func, args, at);
        self.nest -= 1;
        if self.nest == 0 {
            self.budget += outside - NEST_BUDGET;
        }
        result
    }

    fn nested(
        &mut self,
        host: &mut dyn Host,
        func: Value,
        args: Vec<Value>,
        at: usize,
    ) -> Res<Vec<Value>> {
        let mut next = self.begin(host, func, args, at, OPEN);
        loop {
            next = match next {
                Ok(Some(Exit::Nested(values))) => return Ok(values),
                Ok(Some(Exit::Paused)) => {
                    // No `pcall` of the callback may catch this one: it would run on for ever.
                    let raise = self.raise("too long without yielding");
                    self.leave_callback();
                    return Err(raise);
                }
                Ok(Some(_)) => return self.error("callback ended the program"),
                Ok(None) => self.steps(host).map(Some),
                Err(raise) => self.throw(host, raise),
            };
            if let Err(raise) = next {
                // `throw` gives an error back only from the mark of this call.
                next = Err(self.reraise(raise)?);
            }
        }
    }

    /// Drops everything the innermost callback started.
    fn leave_callback(&mut self) {
        loop {
            while let Some(frame) = self.cur.frames.pop() {
                if let Frame::Mark {
                    mark: Mark::Nested,
                    at,
                    ..
                } = frame
                {
                    self.cur.stack.truncate(at);
                    return;
                }
            }
            self.cur.status = Status::Dead;
            self.cur.stack = Vec::new();
            let Some(parent) = self.cur.parent.take() else {
                return;
            };
            self.switch(parent);
            self.chain -= 1;
        }
    }

    /// Whether an error still has frames of this callback to unwind (Ok) or left it (Err).
    fn reraise(&mut self, raise: Raise) -> Result<Raise, Raise> {
        let marks = |t: &Thread| {
            t.frames
                .iter()
                .filter(|f| {
                    matches!(
                        f,
                        Frame::Mark {
                            mark: Mark::Nested,
                            ..
                        }
                    )
                })
                .count() as u32
        };
        let mut open = marks(&self.cur);
        let mut parent = self.cur.parent;
        while let Some(id) = parent {
            let thread = self.heap.threads.at(id);
            open += marks(thread);
            parent = thread.parent;
        }
        if open >= self.nest {
            Ok(raise)
        } else {
            Err(raise)
        }
    }

    pub fn index(&self, of: &Value, key: &Value) -> Res<Value> {
        match self.look(of, key)? {
            Got::Value(value) => Ok(value),
            Got::Call(..) => Ok(Value::Nil),
        }
    }

    fn look(&self, of: &Value, key: &Value) -> Res<Got> {
        let mut of = of.clone();
        for _ in 0..100 {
            let handler = if let Value::Table(t) = of {
                let table = self.heap.tables.at(t);
                let value = table.get(key);
                if !value.is_nil() || table.meta.is_none() {
                    return Ok(Got::Value(value));
                }
                let handler = self.meta(&of, "__index");
                if handler.is_nil() {
                    return Ok(Got::Value(Value::Nil));
                }
                handler
            } else {
                let handler = self.meta(&of, "__index");
                if handler.is_nil() {
                    return self.error(format!("attempt to index ? (a {} value)", of.type_name()));
                }
                handler
            };
            if let Value::Func(_) | Value::Native(_) = handler {
                return Ok(Got::Call(handler, of));
            }
            of = handler;
        }
        self.error("loop in gettable")
    }

    /// Reads `of[key]` onto the stack.
    fn read(&mut self, host: &mut dyn Host, of: Value, key: Value) -> Res<Option<Exit>> {
        match self.look(&of, &key)? {
            Got::Value(value) => {
                self.cur.stack.push(value);
                Ok(None)
            }
            Got::Call(handler, of) => {
                let at = self.cur.stack.len();
                self.begin(host, handler, vec![of, key], at, 1)
            }
        }
    }

    pub fn raw_set(&mut self, table: u32, key: Value, value: Value) -> Res<()> {
        self.heap.fresh += if value.is_nil() { 0 } else { 40 };
        let nil = key.is_nil();
        if self.heap.tables.at_mut(table).set(key, value) {
            return Ok(());
        }
        self.error(if nil {
            "table index is nil"
        } else {
            "table index is NaN"
        })
    }

    fn write(
        &mut self,
        host: &mut dyn Host,
        of: Value,
        key: Value,
        value: Value,
    ) -> Res<Option<Exit>> {
        let mut of = of;
        for _ in 0..100 {
            let handler = self.meta(&of, "__newindex");
            if let Value::Table(t) = of {
                if handler.is_nil() || !self.heap.tables.at(t).get(&key).is_nil() {
                    self.raw_set(t, key, value)?;
                    return Ok(None);
                }
            } else if handler.is_nil() {
                return self.error(format!("attempt to index ? (a {} value)", of.type_name()));
            }
            if let Value::Func(_) | Value::Native(_) = handler {
                let at = self.cur.stack.len();
                return self.begin(host, handler, vec![of, key, value], at, 0);
            }
            of = handler;
        }
        self.error("loop in settable")
    }

    fn pop(&mut self) -> Value {
        self.cur.stack.pop().unwrap_or_default()
    }

    fn arith(&mut self, host: &mut dyn Host, op: Op, a: Value, b: Value) -> Res<Option<Exit>> {
        if let (Some(x), Some(y)) = (a.to_num(), b.to_num()) {
            self.cur.stack.push(Value::Num(compute(op, x, y)));
            return Ok(None);
        }
        let event = match op {
            Op::Add => "__add",
            Op::Sub => "__sub",
            Op::Mul => "__mul",
            Op::Div => "__div",
            Op::Mod => "__mod",
            _ => "__pow",
        };
        match self.either(&a, &b, event) {
            Value::Nil => self.error(format!(
                "attempt to perform arithmetic {event} on {} and {}",
                a.type_name(),
                b.type_name()
            )),
            handler => {
                let at = self.cur.stack.len();
                self.begin(host, handler, vec![a, b], at, 1)
            }
        }
    }

    fn either(&self, a: &Value, b: &Value, event: &str) -> Value {
        match self.meta(a, event) {
            Value::Nil => self.meta(b, event),
            handler => handler,
        }
    }

    fn compare(&mut self, host: &mut dyn Host, op: Op, a: Value, b: Value) -> Res<Option<Exit>> {
        let equal = matches!(op, Op::Eq | Op::Ne);
        let known = if equal {
            let same = a == b;
            match (&a, &b) {
                (Value::Table(_), Value::Table(_)) if !same => None,
                _ => Some(same == (op == Op::Eq)),
            }
        } else {
            match (&a, &b) {
                (Value::Num(x), Value::Num(y)) => Some(match op {
                    Op::Lt => x < y,
                    Op::Le => x <= y,
                    Op::Gt => x > y,
                    _ => x >= y,
                }),
                (Value::Str(x), Value::Str(y)) => Some(match op {
                    Op::Lt => x < y,
                    Op::Le => x <= y,
                    Op::Gt => x > y,
                    _ => x >= y,
                }),
                _ => None,
            }
        };
        if let Some(known) = known {
            self.cur.stack.push(Value::Bool(known));
            return Ok(None);
        }
        // `a > b` asks `b < a`.
        let (a, b) = if matches!(op, Op::Gt | Op::Ge) {
            (b, a)
        } else {
            (a, b)
        };
        let (event, mut not) = match op {
            Op::Eq => ("__eq", false),
            Op::Ne => ("__eq", true),
            Op::Lt | Op::Gt => ("__lt", false),
            _ => ("__le", false),
        };
        let (left, right) = (self.meta(&a, event), self.meta(&b, event));
        let mut args = vec![a.clone(), b.clone()];
        let mut handler = if left == right { left } else { Value::Nil };
        if equal && handler.is_nil() {
            self.cur.stack.push(Value::Bool(op == Op::Ne));
            return Ok(None);
        }
        if event == "__le" && handler.is_nil() {
            // `a <= b` as `not (b < a)`.
            let (left, right) = (self.meta(&a, "__lt"), self.meta(&b, "__lt"));
            if left == right && !left.is_nil() {
                handler = left;
                args.reverse();
                not = true;
            }
        }
        if handler.is_nil() {
            return self.error(format!(
                "attempt to compare {event} on {} and {}",
                a.type_name(),
                b.type_name()
            ));
        }
        let at = self.cur.stack.len();
        self.mark(Mark::Test(not), at, 1)?;
        self.begin(host, handler, args, at, OPEN)
    }

    /// Joins the top `parts` values, right to left.
    fn concat(&mut self, mut parts: u16) -> Res<Option<Exit>> {
        while parts > 1 {
            let n = self.cur.stack.len();
            // As many as join without a metamethod at once.
            let run = self.cur.stack[n - parts as usize..]
                .iter()
                .rev()
                .take_while(|v| matches!(v, Value::Str(_) | Value::Num(_)))
                .count();
            if run >= 2 {
                let pieces: Vec<Str> = self.cur.stack[n - run..]
                    .iter()
                    .filter_map(Value::to_bytes)
                    .collect();
                let size = pieces.iter().map(|p| p.len()).sum();
                self.need(size)?;
                self.charge(size / 16);
                let mut joined = Vec::with_capacity(size);
                pieces.iter().for_each(|p| joined.extend_from_slice(p));
                self.cur.stack.truncate(n - run);
                let joined = self.heap.string(joined);
                self.cur.stack.push(joined);
                parts -= run as u16 - 1;
                continue;
            }
            let (b, a) = (self.pop(), self.pop());
            let handler = self.either(&a, &b, "__concat");
            if handler.is_nil() {
                return self.error(format!(
                    "attempt to concatenate {} and {}",
                    a.type_name(),
                    b.type_name()
                ));
            }
            let at = self.cur.stack.len();
            self.mark(Mark::Concat(parts - 2), at, 1)?;
            let Value::Func(id) = handler else {
                self.cur.frames.pop();
                return self.error("attempt to concatenate with a built-in handler");
            };
            self.enter(id, vec![a, b], at, OPEN)?;
            return Ok(None);
        }
        Ok(None)
    }

    /// Runs instructions until the machine stops or something throws.
    fn steps(&mut self, host: &mut dyn Host) -> Res<Exit> {
        loop {
            if self.budget <= 0 {
                return Ok(Exit::Paused);
            }
            self.budget -= 1;
            if let Some(message) = self.interrupt.take() {
                return self.error(message);
            }
            if self.heap.fresh > self.heap.live.max(1 << 20) {
                if self.nest == 0 {
                    self.collect()?;
                } else {
                    self.need(0)?;
                }
            }
            if let Some(exit) = self.step(host)? {
                return Ok(exit);
            }
        }
    }

    fn step(&mut self, host: &mut dyn Host) -> Res<Option<Exit>> {
        let Some(Frame::Lua(call)) = self.cur.frames.last_mut() else {
            return Ok(Some(Exit::Failed(s("the machine lost its frame"))));
        };
        let op = call.proto.code[call.pc];
        call.pc += 1;
        let base = call.base;
        let stack = &mut self.cur.stack;
        match op {
            Op::Nil => stack.push(Value::Nil),
            Op::True => stack.push(Value::Bool(true)),
            Op::False => stack.push(Value::Bool(false)),
            Op::Const(i) => stack.push(call.proto.consts[i as usize].clone()),
            Op::Pop(n) => stack.truncate(stack.len() - n as usize),
            Op::Dup => {
                let top = stack.last().cloned().unwrap_or_default();
                stack.push(top);
            }
            Op::Get(slot) => {
                let value = stack[base + slot as usize].clone();
                stack.push(value);
            }
            Op::Set(slot) => {
                let value = stack.pop().unwrap_or_default();
                stack[base + slot as usize] = value;
            }
            Op::NewCell(slot) => {
                let value = stack.pop().unwrap_or_default();
                self.heap.fresh += 24;
                stack[base + slot as usize] = Value::Cell(self.heap.cells.add(value));
            }
            Op::CellGet(slot) => {
                let value = match stack[base + slot as usize] {
                    Value::Cell(cell) => self.heap.cells.at(cell).clone(),
                    _ => Value::Nil,
                };
                stack.push(value);
            }
            Op::CellSet(slot) => {
                let value = stack.pop().unwrap_or_default();
                if let Value::Cell(cell) = stack[base + slot as usize] {
                    *self.heap.cells.at_mut(cell) = value;
                }
            }
            Op::UpGet(up) => {
                let cell = self.heap.funcs.at(call.func).ups[up as usize];
                stack.push(self.heap.cells.at(cell).clone());
            }
            Op::UpSet(up) => {
                let cell = self.heap.funcs.at(call.func).ups[up as usize];
                *self.heap.cells.at_mut(cell) = stack.pop().unwrap_or_default();
            }
            Op::GlobalGet(name) => {
                let env = self.heap.funcs.at(call.func).env;
                let name = &call.proto.consts[name as usize];
                let table = self.heap.tables.at(env);
                let value = table.get(name);
                if !value.is_nil() || table.meta.is_none() {
                    stack.push(value);
                } else {
                    let name = name.clone();
                    return self.read(host, Value::Table(env), name);
                }
            }
            Op::GlobalSet(name) => {
                let env = self.heap.funcs.at(call.func).env;
                let name = call.proto.consts[name as usize].clone();
                let value = self.pop();
                return self.write(host, Value::Table(env), name, value);
            }
            Op::NewTable => {
                let table = self.heap.table(Table::default());
                stack.push(table);
            }
            Op::Index => {
                let (key, of) = (self.pop(), self.pop());
                return self.read(host, of, key);
            }
            Op::IndexConst(name) => {
                let of = stack.pop().unwrap_or_default();
                let name = call.proto.consts[name as usize].clone();
                return self.read(host, of, name);
            }
            Op::Method(name) => {
                // The function goes under the object.
                let of = stack.last().cloned().unwrap_or_default();
                let name = call.proto.consts[name as usize].clone();
                match self.look(&of, &name)? {
                    Got::Value(func) => {
                        let at = self.cur.stack.len() - 1;
                        self.cur.stack.insert(at, func);
                    }
                    Got::Call(handler, from) => {
                        // shortcut: an `__index` function behind `a:b()` cannot yield or be paused.
                        let found = self.call_now(host, handler, vec![from, name])?;
                        let at = self.cur.stack.len() - 1;
                        self.cur
                            .stack
                            .insert(at, found.into_iter().next().unwrap_or_default());
                    }
                }
            }
            Op::SetAt(at) => {
                let value = stack.pop().unwrap_or_default();
                let of = stack[base + at as usize].clone();
                let key = stack[base + at as usize + 1].clone();
                return self.write(host, of, key, value);
            }
            Op::SetList { at, from } => {
                let at = base + at as usize;
                let items = stack.split_off(at + 1);
                self.budget -= items.len() as i64 / 4;
                if let Value::Table(table) = stack[at] {
                    self.heap.fresh += items.len() * 24;
                    let table = self.heap.tables.at_mut(table);
                    for (i, item) in items.into_iter().enumerate() {
                        table.set(Value::Num(f64::from(from) + i as f64), item);
                    }
                }
            }
            Op::Call { at, rets, .. } => {
                let at = base + at as usize;
                let args = stack.split_off(at + 1);
                let func = stack.pop().unwrap_or_default();
                self.budget -= args.len() as i64 / 8;
                if let Value::Func(id) = func {
                    self.enter(id, args, at, rets)?;
                } else {
                    return self.begin(host, func, args, at, rets);
                }
            }
            Op::Vararg(rets) => {
                let n = if rets == OPEN {
                    call.varargs.len()
                } else {
                    rets as usize
                };
                self.budget -= n as i64 / 8;
                if stack.len() + n > MAX_STACK {
                    return self.error("stack overflow");
                }
                stack.extend((0..n).map(|i| call.varargs.get(i).cloned().unwrap_or_default()));
            }
            Op::Return(at) => {
                let values = stack.split_off(base + at as usize);
                let (at, rets) = (call.at, call.rets);
                self.cur.frames.pop();
                self.cur.stack.truncate(base);
                return self.deliver(at, rets, values);
            }
            Op::Closure(i) => {
                let proto = call.proto.protos[i as usize].clone();
                let own = self.heap.funcs.at(call.func);
                let ups: Arc<[u32]> = proto
                    .ups
                    .iter()
                    .map(|up| match up {
                        Capture::Up(up) => own.ups[*up as usize],
                        Capture::Slot(slot) => match stack[base + *slot as usize] {
                            Value::Cell(cell) => cell,
                            _ => 0,
                        },
                    })
                    .collect();
                let env = own.env;
                self.heap.fresh += 64 + ups.len() * 4;
                stack.push(Value::Func(self.heap.funcs.add(Closure {
                    proto,
                    ups,
                    env,
                })));
            }
            Op::Jump(to) => call.pc = to as usize,
            Op::JumpIfNot(to) => {
                if !stack.pop().is_some_and(|v| v.truthy()) {
                    call.pc = to as usize;
                }
            }
            Op::JumpIfNotKeep(to) => {
                if stack.last().is_some_and(Value::truthy) {
                    stack.pop();
                } else {
                    call.pc = to as usize;
                }
            }
            Op::JumpIfKeep(to) => {
                if stack.last().is_some_and(Value::truthy) {
                    call.pc = to as usize;
                } else {
                    stack.pop();
                }
            }
            Op::ForPrep(slot) => {
                let slot = base + slot as usize;
                for (i, what) in ["initial", "limit", "step"].iter().enumerate() {
                    match stack[slot + i].to_num() {
                        Some(n) => stack[slot + i] = Value::Num(n),
                        None => {
                            let what = format!("'for' {what} value must be a number");
                            return self.error(what);
                        }
                    }
                }
            }
            Op::ForTest { slot, out } => {
                let at = base + slot as usize;
                if let (Value::Num(i), Value::Num(limit), Value::Num(step)) =
                    (&stack[at], &stack[at + 1], &stack[at + 2])
                {
                    let i = *i;
                    if (*step > 0.0 && i <= *limit) || (*step <= 0.0 && i >= *limit) {
                        stack.push(Value::Num(i));
                    } else {
                        call.pc = out as usize;
                    }
                }
            }
            Op::ForStep(slot) => {
                let at = base + slot as usize;
                if let (Value::Num(i), Value::Num(step)) = (&stack[at], &stack[at + 2]) {
                    stack[at] = Value::Num(i + step);
                }
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Mod | Op::Pow => {
                let (b, a) = (self.pop(), self.pop());
                if let (Value::Num(x), Value::Num(y)) = (&a, &b) {
                    self.cur.stack.push(Value::Num(compute(op, *x, *y)));
                    return Ok(None);
                }
                return self.arith(host, op, a, b);
            }
            Op::Concat(parts) => return self.concat(parts),
            Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let (b, a) = (self.pop(), self.pop());
                return self.compare(host, op, a, b);
            }
            Op::Neg => {
                let a = self.pop();
                if let Some(n) = a.to_num() {
                    self.cur.stack.push(Value::Num(-n));
                    return Ok(None);
                }
                let handler = self.meta(&a, "__unm");
                if handler.is_nil() {
                    return self.error(format!(
                        "attempt to perform arithmetic on {}",
                        a.type_name()
                    ));
                }
                let at = self.cur.stack.len();
                return self.begin(host, handler, vec![a], at, 1);
            }
            Op::Not => {
                let a = stack.pop().is_some_and(|v| v.truthy());
                stack.push(Value::Bool(!a));
            }
            Op::Len => {
                let a = self.pop();
                let len = match &a {
                    Value::Str(text) => text.len(),
                    Value::Table(t) => self.heap.tables.at(*t).len(),
                    _ => return self.error(format!("attempt to get length of {}", a.type_name())),
                };
                self.cur.stack.push(Value::Num(len as f64));
            }
        }
        Ok(None)
    }
}

fn compute(op: Op, a: f64, b: f64) -> f64 {
    match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => a / b,
        Op::Mod => a - b * (a / b).floor(),
        _ => a.powf(b),
    }
}
