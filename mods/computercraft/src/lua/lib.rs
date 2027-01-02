//! The standard functions a program has: Lua 5.1's without files, the system, `debug` and `print`, which the
//! computer's own start-up program defines (`LuaJLuaMachine`).

use super::pattern::{Capture, Matcher};
use super::value::{number_text, s, Str, Value};
use super::vm::{Act, Host, Raise, Res, Status, Thread, Vm};

/// The chunk name of `prelude.lua`: its frames are not the program's.
pub const SOURCE: &str = "[Lua]";

/// Library ("" for a global) and name of each function; its place here is its number.
const FUNCTIONS: &[(&str, &str)] = &[
    ("", "assert"),
    ("", "error"),
    ("", "getfenv"),
    ("", "getmetatable"),
    ("", "ipairs"),
    ("", "loadstring"),
    ("", "next"),
    ("", "pairs"),
    ("", "pcall"),
    ("", "rawequal"),
    ("", "rawget"),
    ("", "rawset"),
    ("", "select"),
    ("", "setfenv"),
    ("", "setmetatable"),
    ("", "tonumber"),
    ("", "tostring"),
    ("", "type"),
    ("", "unpack"),
    ("", "xpcall"),
    ("coroutine", "create"),
    ("coroutine", "resume"),
    ("coroutine", "running"),
    ("coroutine", "status"),
    ("coroutine", "yield"),
    ("math", "abs"),
    ("math", "acos"),
    ("math", "asin"),
    ("math", "atan"),
    ("math", "atan2"),
    ("math", "ceil"),
    ("math", "cos"),
    ("math", "cosh"),
    ("math", "deg"),
    ("math", "exp"),
    ("math", "floor"),
    ("math", "fmod"),
    ("math", "frexp"),
    ("math", "ldexp"),
    ("math", "log"),
    ("math", "log10"),
    ("math", "max"),
    ("math", "min"),
    ("math", "modf"),
    ("math", "pow"),
    ("math", "rad"),
    ("math", "random"),
    ("math", "randomseed"),
    ("math", "sin"),
    ("math", "sinh"),
    ("math", "sqrt"),
    ("math", "tan"),
    ("math", "tanh"),
    ("string", "byte"),
    ("string", "char"),
    ("string", "find"),
    ("string", "format"),
    ("string", "gsub"),
    ("string", "len"),
    ("string", "lower"),
    ("string", "match"),
    ("string", "rep"),
    ("string", "reverse"),
    ("string", "sub"),
    ("string", "upper"),
    ("table", "concat"),
    ("table", "getn"),
    ("table", "insert"),
    ("table", "maxn"),
    ("table", "remove"),
    ("table", "sort"),
    // Not in any library.
    ("-", "ipairs_step"),
    ("-", "gmatch_step"),
];

/// Matcher steps one pattern call may take.
const PATTERN_STEPS: i64 = 3_000_000;

fn number_of(library: &str, name: &str) -> Value {
    let at = FUNCTIONS.iter().position(|f| *f == (library, name));
    Value::Native(at.unwrap_or(0) as u32)
}

/// Puts the functions into the globals of a new machine.
pub fn install(vm: &mut Vm) {
    for library in ["coroutine", "math", "string", "table"] {
        let table = vm.new_table([]);
        vm.set_global(library, table);
    }
    for (i, (library, name)) in FUNCTIONS.iter().enumerate() {
        let func = Value::Native(i as u32);
        match (*library, vm.global(library)) {
            ("", _) => vm.set_global(name, func),
            (_, Value::Table(table)) => {
                vm.heap.tables.at_mut(table).set(s(name), func);
            }
            _ => {}
        }
    }
    if let Value::Table(math) = vm.global("math") {
        let math = vm.heap.tables.at_mut(math);
        math.set(s("pi"), Value::Num(std::f64::consts::PI));
        math.set(s("huge"), Value::Num(f64::INFINITY));
    }
    vm.set_global("_VERSION", s("Luaj-jse 2.0.3"));
    vm.set_global("_G", Value::Table(vm.globals));
    let source = include_str!("prelude.lua");
    if let Ok(prelude) = vm.load(source.as_bytes(), &format!("={SOURCE}")) {
        vm.start(prelude);
        vm.resume(&mut NoHost, vec![number_of("-", "gmatch_step")], 10_000);
    }
}

struct NoHost;

impl Host for NoHost {
    fn call(&mut self, vm: &mut Vm, _: u32, _: Vec<Value>) -> Res<Vec<Value>> {
        vm.error("no host")
    }
}

/// The arguments of a call, checked as LuaJ does.
struct Args(Vec<Value>);

impl Args {
    fn get(&self, i: usize) -> Value {
        self.0.get(i).cloned().unwrap_or_default()
    }

    /// The type of an argument for a message; one that is not there is "nil" too.
    fn wrong<T>(&self, vm: &Vm, i: usize, wanted: &str) -> Res<T> {
        let got = self.0.get(i).map_or("nil", Value::type_name);
        vm.error(format!("bad argument: {wanted} expected, got {got}"))
    }

    fn num(&self, vm: &Vm, i: usize) -> Res<f64> {
        match self.0.get(i).and_then(Value::to_num) {
            Some(n) => Ok(n),
            None => self.wrong(vm, i, "number"),
        }
    }

    fn num_or(&self, vm: &Vm, i: usize, default: f64) -> Res<f64> {
        if self.get(i).is_nil() {
            return Ok(default);
        }
        self.num(vm, i)
    }

    fn str(&self, vm: &Vm, i: usize) -> Res<Str> {
        match self.0.get(i).and_then(Value::to_bytes) {
            Some(text) => Ok(text),
            None => self.wrong(vm, i, "string"),
        }
    }

    fn table(&self, vm: &Vm, i: usize) -> Res<u32> {
        match self.0.get(i) {
            Some(Value::Table(t)) => Ok(*t),
            _ => self.wrong(vm, i, "table"),
        }
    }

    fn thread(&self, vm: &Vm, i: usize) -> Res<u32> {
        match self.0.get(i) {
            Some(Value::Thread(t)) => Ok(*t),
            _ => self.wrong(vm, i, "thread"),
        }
    }
}

fn one(value: Value) -> Res<Act> {
    Ok(Act::Values(vec![value]))
}

fn num(n: f64) -> Res<Act> {
    one(Value::Num(n))
}

fn text(vm: &mut Vm, bytes: Vec<u8>) -> Res<Act> {
    let value = vm.heap.string(bytes);
    one(value)
}

/// `tostring` without a metamethod.
fn plain_text(value: &Value) -> String {
    match value {
        Value::Nil => "nil".into(),
        Value::Bool(b) => b.to_string(),
        Value::Num(n) => number_text(*n),
        Value::Str(text) => String::from_utf8_lossy(text).into_owned(),
        Value::Native(i) => format!("function: builtin{i}"),
        Value::Table(i) | Value::Func(i) | Value::Thread(i) | Value::Cell(i) => {
            format!("{}: {:x}", value.type_name(), 0x10_0000 + i * 24)
        }
    }
}

/// A string position as Lua counts it: from 1, negative from the end.
fn place(at: f64, len: usize) -> f64 {
    if at < 0.0 {
        (len as f64 + at.trunc() + 1.0).max(0.0)
    } else {
        at.trunc()
    }
}

/// The byte range `from..to` of `i`, `j`.
fn range(i: f64, j: f64, len: usize) -> std::ops::Range<usize> {
    let from = place(i, len).max(1.0);
    let to = place(j, len).min(len as f64);
    if from > to {
        0..0
    } else {
        from as usize - 1..to as usize
    }
}

/// Runs the machine's function `id`.
pub fn call(vm: &mut Vm, host: &mut dyn Host, id: u32, args: Vec<Value>) -> Res<Act> {
    let args = Args(args);
    match FUNCTIONS.get(id as usize) {
        Some(("" | "-", name)) => base(vm, name, args),
        Some(("coroutine", name)) => coroutine(vm, name, args),
        Some(("math", name)) => math(vm, name, args),
        Some(("string", name)) => string(vm, host, name, args),
        Some((_, name)) => table(vm, host, name, args),
        None => vm.error("no such function"),
    }
}

fn base(vm: &mut Vm, name: &str, mut args: Args) -> Res<Act> {
    match name {
        "assert" => {
            if args.get(0).truthy() {
                return Ok(Act::Values(args.0));
            }
            match args.get(1) {
                Value::Nil => vm.error("assertion failed!"),
                message => match message.to_text() {
                    Some(message) => vm.error(message),
                    None => Err(Raise(message)),
                },
            }
        }
        "error" => {
            let level = args.num_or(vm, 1, 1.0)?;
            let message = args.get(0);
            let place = if level >= 1.0 {
                vm.place(level as usize)
            } else {
                None
            };
            Err(Raise(match (place, message.to_text()) {
                (Some(place), Some(text)) => s(&format!("{place}: {text}")),
                _ => message,
            }))
        }
        "getfenv" => {
            let env = match args.get(0) {
                Value::Func(f) => vm.heap.funcs.at(f).env,
                Value::Native(_) => vm.globals,
                _ => match args.num_or(vm, 0, 1.0)? {
                    n if n <= 0.0 => vm.globals,
                    n => match vm.func_at(n as usize) {
                        Some(f) => vm.heap.funcs.at(f).env,
                        None => return vm.error("bad argument #1: invalid level"),
                    },
                },
            };
            one(Value::Table(env))
        }
        "setfenv" => {
            let env = args.table(vm, 1)?;
            let func = match args.get(0) {
                Value::Func(f) => f,
                Value::Native(_) => {
                    return vm.error("'setfenv' cannot change environment of given object")
                }
                _ => match args.num(vm, 0)? {
                    n if n <= 0.0 => {
                        vm.globals = env;
                        return Ok(Act::Values(Vec::new()));
                    }
                    n => match vm.func_at(n as usize) {
                        Some(f) => f,
                        None => return vm.error("bad argument #1: invalid level"),
                    },
                },
            };
            vm.heap.funcs.at_mut(func).env = env;
            one(Value::Func(func))
        }
        "getmetatable" => {
            let value = args.get(0);
            let shown = vm.meta(&value, "__metatable");
            one(if shown.is_nil() {
                vm.meta_of(&value).map(Value::Table).unwrap_or_default()
            } else {
                shown
            })
        }
        "setmetatable" => {
            let table = args.table(vm, 0)?;
            let meta = match args.get(1) {
                Value::Nil if args.0.len() > 1 => None,
                Value::Table(meta) => Some(meta),
                _ => return args.wrong(vm, 1, "table"),
            };
            if !vm.meta(&Value::Table(table), "__metatable").is_nil() {
                return vm.error("cannot change a protected metatable");
            }
            vm.heap.tables.at_mut(table).meta = meta;
            one(Value::Table(table))
        }
        "ipairs" => {
            let table = args.table(vm, 0)?;
            Ok(Act::Values(vec![
                number_of("-", "ipairs_step"),
                Value::Table(table),
                Value::Num(0.0),
            ]))
        }
        "ipairs_step" => {
            let table = args.table(vm, 0)?;
            let next = Value::Num(args.num(vm, 1)? + 1.0);
            let value = vm.heap.tables.at(table).get(&next);
            Ok(Act::Values(if value.is_nil() {
                vec![Value::Nil]
            } else {
                vec![next, value]
            }))
        }
        "pairs" => {
            let table = args.table(vm, 0)?;
            Ok(Act::Values(vec![
                number_of("", "next"),
                Value::Table(table),
                Value::Nil,
            ]))
        }
        "next" => {
            let table = args.table(vm, 0)?;
            match vm.heap.tables.at(table).next(&args.get(1)) {
                Some(Some((key, value))) => Ok(Act::Values(vec![key, value])),
                Some(None) => one(Value::Nil),
                None => vm.error("invalid key to 'next'"),
            }
        }
        "loadstring" => {
            let source = args.str(vm, 0)?;
            let name = args.get(1).to_text().unwrap_or_else(|| "string".into());
            vm.charge(source.len());
            Ok(Act::Values(match vm.load(&source, &name) {
                Ok(func) => vec![func],
                Err(message) => vec![Value::Nil, vm.raise(message).0],
            }))
        }
        "pcall" => {
            if args.0.is_empty() {
                return vm.error("bad argument #1: value expected");
            }
            let func = args.0.remove(0);
            Ok(Act::Pcall(func, args.0))
        }
        "xpcall" => Ok(Act::Xpcall(args.get(0), args.get(1))),
        "rawequal" => one(Value::Bool(args.get(0) == args.get(1))),
        "rawget" => {
            let table = args.table(vm, 0)?;
            one(vm.heap.tables.at(table).get(&args.get(1)))
        }
        "rawset" => {
            let table = args.table(vm, 0)?;
            vm.raw_set(table, args.get(1), args.get(2))?;
            one(Value::Table(table))
        }
        "select" => {
            if args.get(0).to_bytes().as_deref() == Some(b"#") {
                return num(args.0.len() as f64 - 1.0);
            }
            let n = args.num(vm, 0)?;
            let count = args.0.len() as f64 - 1.0;
            let from = if n < 0.0 { count + n + 1.0 } else { n };
            if from < 1.0 {
                return vm.error("bad argument #1: index out of range");
            }
            let from = (from as usize).min(args.0.len());
            Ok(Act::Values(args.0.split_off(from)))
        }
        "tonumber" => {
            let base = args.num_or(vm, 1, 10.0)?;
            let value = args.get(0);
            if base == 10.0 {
                return one(value.to_num().map(Value::Num).unwrap_or_default());
            }
            if !(2.0..=36.0).contains(&base) {
                return vm.error("bad argument #2: base out of range");
            }
            let digits = value.to_text().unwrap_or_default();
            let digits = digits.trim();
            let (minus, digits) = match digits.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, digits),
            };
            let digits = digits
                .strip_prefix("0x")
                .filter(|_| base == 16.0)
                .unwrap_or(digits);
            let mut n = 0.0;
            for c in digits.chars() {
                match c.to_digit(base as u32) {
                    Some(d) => n = n * base + f64::from(d),
                    None => return one(Value::Nil),
                }
            }
            one(if digits.is_empty() {
                Value::Nil
            } else {
                Value::Num(if minus { -n } else { n })
            })
        }
        "tostring" => {
            let value = args.get(0);
            let handler = vm.meta(&value, "__tostring");
            if !handler.is_nil() {
                return Ok(Act::Call(handler, vec![value]));
            }
            one(match value {
                Value::Str(_) => value,
                other => s(&plain_text(&other)),
            })
        }
        "type" => {
            if args.0.is_empty() {
                return vm.error("bad argument #1: value expected");
            }
            one(s(args.0[0].type_name()))
        }
        "unpack" => {
            let table = args.table(vm, 0)?;
            let from = args.num_or(vm, 1, 1.0)?;
            let len = vm.heap.tables.at(table).len();
            let to = args.num_or(vm, 2, len as f64)?;
            if to - from >= 100_000.0 {
                return vm.error("too many results to unpack");
            }
            let count = (to - from + 1.0).max(0.0) as usize;
            vm.charge(count / 8);
            let table = vm.heap.tables.at(table);
            Ok(Act::Values(
                (0..count)
                    .map(|i| table.get(&Value::Num(from + i as f64)))
                    .collect(),
            ))
        }
        _ => {
            // gmatch_step: text, pattern, place -> next place, captures
            let (subject, pattern) = (args.str(vm, 0)?, args.str(vm, 1)?);
            let from = args.num(vm, 2)? as usize - 1;
            let mut matcher = Matcher::new(&subject, &pattern, PATTERN_STEPS);
            let found = matcher.find(from);
            vm.charge((PATTERN_STEPS - matcher.steps) as usize);
            match found {
                Ok(Some((start, end))) => {
                    let mut out = captures(vm, &subject, &matcher.captures, Some((start, end)))?;
                    // An empty match moves on by one.
                    let next = if end == start { end + 1 } else { end };
                    out.insert(0, Value::Num(next as f64 + 1.0));
                    Ok(Act::Values(out))
                }
                Ok(None) => one(Value::Nil),
                Err(message) => vm.error(message),
            }
        }
    }
}

fn coroutine(vm: &mut Vm, name: &str, mut args: Args) -> Res<Act> {
    match name {
        "create" => {
            let body = args.get(0);
            if !matches!(body, Value::Func(_) | Value::Native(_)) {
                return args.wrong(vm, 0, "function");
            }
            vm.heap.fresh += 256;
            one(Value::Thread(vm.heap.threads.add(Thread::new(body))))
        }
        "resume" => {
            let thread = args.thread(vm, 0)?;
            args.0.remove(0);
            Ok(Act::Resume(thread, args.0))
        }
        "running" => one(vm.running().map(Value::Thread).unwrap_or_default()),
        "status" => {
            let thread = args.thread(vm, 0)?;
            one(s(match vm.status(thread) {
                Status::Suspended => "suspended",
                Status::Running => "running",
                Status::Normal => "normal",
                Status::Dead => "dead",
            }))
        }
        _ => Ok(Act::Yield(args.0)),
    }
}

fn math(vm: &mut Vm, name: &str, args: Args) -> Res<Act> {
    match name {
        "random" => {
            // xorshift64*
            vm.random ^= vm.random >> 12;
            vm.random ^= vm.random << 25;
            vm.random ^= vm.random >> 27;
            let bits = vm.random.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11;
            let roll = bits as f64 / (1u64 << 53) as f64;
            let (low, high) = match args.0.len() {
                0 => return num(roll),
                1 => (1.0, args.num(vm, 0)?),
                _ => (args.num(vm, 0)?, args.num(vm, 1)?),
            };
            if high < low {
                return vm.error("bad argument #1: interval is empty");
            }
            return num(low.floor() + (roll * (high.floor() - low.floor() + 1.0)).floor());
        }
        "randomseed" => {
            vm.random = args.num(vm, 0)?.to_bits() | 1;
            return Ok(Act::Values(Vec::new()));
        }
        _ => {}
    }
    let a = args.num(vm, 0)?;
    num(match name {
        "abs" => a.abs(),
        "acos" => a.acos(),
        "asin" => a.asin(),
        "atan" => a.atan(),
        "atan2" => a.atan2(args.num(vm, 1)?),
        "ceil" => a.ceil(),
        "cos" => a.cos(),
        "cosh" => a.cosh(),
        "deg" => a.to_degrees(),
        "exp" => a.exp(),
        "floor" => a.floor(),
        "fmod" => a % args.num(vm, 1)?,
        "frexp" => {
            if a == 0.0 || !a.is_finite() {
                return Ok(Act::Values(vec![Value::Num(a), Value::Num(0.0)]));
            }
            let mut exponent = a.abs().log2().floor() + 1.0;
            let mut part = a / exponent.exp2();
            if part.abs() >= 1.0 {
                part /= 2.0;
                exponent += 1.0;
            }
            return Ok(Act::Values(vec![Value::Num(part), Value::Num(exponent)]));
        }
        "ldexp" => a * args.num(vm, 1)?.exp2(),
        "log" => a.ln(),
        "log10" => a.log10(),
        "max" | "min" => {
            let mut best = a;
            for i in 1..args.0.len() {
                let b = args.num(vm, i)?;
                if (name == "max") == (b > best) && b != best {
                    best = b;
                }
            }
            best
        }
        "modf" => {
            let whole = a.trunc();
            let part = if a.is_infinite() { 0.0 } else { a - whole };
            return Ok(Act::Values(vec![Value::Num(whole), Value::Num(part)]));
        }
        "pow" => a.powf(args.num(vm, 1)?),
        "rad" => a.to_radians(),
        "sin" => a.sin(),
        "sinh" => a.sinh(),
        "sqrt" => a.sqrt(),
        "tan" => a.tan(),
        _ => a.tanh(),
    })
}

/// The captures of a match, or the whole match when `whole` is given and there are none.
fn captures(
    vm: &mut Vm,
    subject: &[u8],
    found: &[Capture],
    whole: Option<(usize, usize)>,
) -> Res<Vec<Value>> {
    if let (true, Some((from, to))) = (found.is_empty(), whole) {
        return Ok(vec![vm.heap.string(subject[from..to].to_vec())]);
    }
    found
        .iter()
        .map(|c| match c {
            Capture::Span(from, to) => Ok(vm.heap.string(subject[*from..*to].to_vec())),
            Capture::Position(at) => Ok(Value::Num(*at as f64 + 1.0)),
            Capture::Open(_) => vm.error("unfinished capture"),
        })
        .collect()
}

fn string(vm: &mut Vm, host: &mut dyn Host, name: &str, args: Args) -> Res<Act> {
    if name == "char" {
        let mut out = Vec::new();
        for i in 0..args.0.len() {
            let code = args.num(vm, i)?;
            if !(0.0..256.0).contains(&code) {
                return vm.error(format!("bad argument #{}: invalid value", i + 1));
            }
            out.push(code as u8);
        }
        return text(vm, out);
    }
    let subject = args.str(vm, 0)?;
    vm.charge(subject.len() / 64);
    match name {
        "byte" => {
            let i = args.num_or(vm, 1, 1.0)?;
            let j = args.num_or(vm, 2, i)?;
            let bytes = &subject[range(i, j, subject.len())];
            if bytes.len() > 100_000 {
                return vm.error("string slice too long");
            }
            Ok(Act::Values(
                bytes.iter().map(|b| Value::Num(f64::from(*b))).collect(),
            ))
        }
        "find" | "match" => {
            let pattern = args.str(vm, 1)?;
            let from = place(args.num_or(vm, 2, 1.0)?, subject.len()).max(1.0) as usize - 1;
            if from > subject.len() {
                return one(Value::Nil);
            }
            let special = |b: &u8| b"^$*+?.([%-".contains(b);
            if name == "find" && (args.get(3).truthy() || !pattern.iter().any(special)) {
                let found = if pattern.is_empty() {
                    Some(from)
                } else {
                    vm.charge((subject.len() - from) * pattern.len().min(16) / 16);
                    subject[from..]
                        .windows(pattern.len())
                        .position(|w| *w == *pattern)
                        .map(|at| at + from)
                };
                return Ok(Act::Values(match found {
                    Some(at) => vec![
                        Value::Num(at as f64 + 1.0),
                        Value::Num((at + pattern.len()) as f64),
                    ],
                    None => vec![Value::Nil],
                }));
            }
            let mut matcher = Matcher::new(&subject, &pattern, PATTERN_STEPS);
            let found = matcher.find(from);
            vm.charge((PATTERN_STEPS - matcher.steps) as usize);
            match found {
                Ok(Some((start, end))) if name == "find" => {
                    let mut out = vec![Value::Num(start as f64 + 1.0), Value::Num(end as f64)];
                    out.extend(captures(vm, &subject, &matcher.captures, None)?);
                    Ok(Act::Values(out))
                }
                Ok(Some(whole)) => {
                    captures(vm, &subject, &matcher.captures, Some(whole)).map(Act::Values)
                }
                Ok(None) => one(Value::Nil),
                Err(message) => vm.error(message),
            }
        }
        "format" => format(vm, &subject, &args),
        "gsub" => gsub(vm, host, &subject, &args),
        "len" => num(subject.len() as f64),
        "lower" => text(vm, subject.to_ascii_lowercase()),
        "upper" => text(vm, subject.to_ascii_uppercase()),
        "rep" => {
            let n = args.num(vm, 1)?.max(0.0) as usize;
            let size = subject.len().saturating_mul(n);
            vm.need(size)?;
            vm.charge(size / 16);
            text(vm, subject.repeat(n))
        }
        "reverse" => text(vm, subject.iter().rev().copied().collect()),
        _ => {
            let (i, j) = (args.num(vm, 1)?, args.num_or(vm, 2, -1.0)?);
            text(vm, subject[range(i, j, subject.len())].to_vec())
        }
    }
}

fn gsub(vm: &mut Vm, host: &mut dyn Host, subject: &[u8], args: &Args) -> Res<Act> {
    let pattern = args.str(vm, 1)?;
    let with = args.get(2);
    if !matches!(
        with,
        Value::Str(_) | Value::Num(_) | Value::Table(_) | Value::Func(_) | Value::Native(_)
    ) {
        return vm.error("bad argument: string/function/table expected");
    }
    let limit = args.num_or(vm, 3, f64::INFINITY)?;
    let anchored = pattern.first() == Some(&b'^');
    let mut matcher = Matcher::new(subject, &pattern, PATTERN_STEPS);
    let mut out = Vec::new();
    let (mut at, mut count) = (0, 0.0);
    while count < limit {
        let end = match matcher.at(at) {
            Ok(end) => end,
            Err(message) => return vm.error(message),
        };
        if let Some(end) = end {
            count += 1.0;
            let found = matcher.captures.clone();
            let value = match &with {
                Value::Table(_) => {
                    let key = captures(vm, subject, &found, Some((at, end)))?.swap_remove(0);
                    vm.index(&with, &key)?
                }
                Value::Func(_) | Value::Native(_) => {
                    let given = captures(vm, subject, &found, Some((at, end)))?;
                    let given = vm.call_now(host, with.clone(), given)?;
                    given.into_iter().next().unwrap_or_default()
                }
                other => {
                    let text = other.to_bytes().unwrap_or_else(|| Vec::new().into());
                    let text = fill_in(vm, &text, subject, &found, (at, end))?;
                    Value::Str(text.into())
                }
            };
            match value {
                Value::Nil | Value::Bool(false) => out.extend_from_slice(&subject[at..end]),
                other => match other.to_bytes() {
                    Some(bytes) => out.extend_from_slice(&bytes),
                    None => {
                        return vm.error(format!(
                            "invalid replacement value (a {})",
                            other.type_name()
                        ))
                    }
                },
            }
            vm.need(out.len())?;
        }
        match end {
            Some(end) if end > at => at = end,
            _ if at < subject.len() => {
                out.push(subject[at]);
                at += 1;
            }
            _ => {
                at += 1;
                break;
            }
        }
        if anchored {
            break;
        }
    }
    vm.charge((PATTERN_STEPS - matcher.steps) as usize);
    out.extend_from_slice(subject.get(at..).unwrap_or_default());
    let out = vm.heap.string(out);
    Ok(Act::Values(vec![out, Value::Num(count)]))
}

/// The replacement text with `%0` to `%9` filled in.
fn fill_in(
    vm: &mut Vm,
    text: &[u8],
    subject: &[u8],
    found: &[Capture],
    whole: (usize, usize),
) -> Res<Vec<u8>> {
    let mut out = Vec::new();
    let mut bytes = text.iter();
    while let Some(&b) = bytes.next() {
        if b != b'%' {
            out.push(b);
            continue;
        }
        match bytes.next() {
            Some(b'0') => out.extend_from_slice(&subject[whole.0..whole.1]),
            Some(d) if d.is_ascii_digit() => {
                let i = (d - b'0') as usize - 1;
                let all = captures(vm, subject, found, Some(whole))?;
                match all.get(i).and_then(Value::to_bytes) {
                    Some(bytes) => out.extend_from_slice(&bytes),
                    None => return vm.error("invalid capture index"),
                }
            }
            Some(&other) => out.push(other),
            None => {}
        }
    }
    Ok(out)
}

/// `string.format`.
fn format(vm: &mut Vm, pattern: &[u8], args: &Args) -> Res<Act> {
    let mut out: Vec<u8> = Vec::new();
    let mut at = 0;
    let mut next = 0;
    while at < pattern.len() {
        let b = pattern[at];
        at += 1;
        if b != b'%' {
            out.push(b);
            continue;
        }
        if pattern.get(at) == Some(&b'%') {
            out.push(b'%');
            at += 1;
            continue;
        }
        let run = |from: usize, wanted: &dyn Fn(u8) -> bool| {
            from + pattern[from..].iter().take_while(|b| wanted(**b)).count()
        };
        let flags_end = run(at, &|b| b"-+ #0".contains(&b));
        let flags = &pattern[at..flags_end];
        if flags.len() > 5 {
            return vm.error("invalid format (repeated flags)");
        }
        let width_end = run(flags_end, &|b| b.is_ascii_digit());
        let read = |from: usize, to: usize| {
            std::str::from_utf8(&pattern[from..to])
                .ok()
                .and_then(|t| t.parse::<usize>().ok())
        };
        let width = read(flags_end, width_end).unwrap_or(0);
        at = width_end;
        let mut precision = None;
        if pattern.get(at) == Some(&b'.') {
            let end = run(at + 1, &|b| b.is_ascii_digit());
            precision = Some(read(at + 1, end).unwrap_or(0));
            at = end;
        }
        if width > 99 || precision.is_some_and(|p| p > 99) {
            return vm.error("invalid format (width or precision too long)");
        }
        let kind = pattern.get(at).copied().unwrap_or(0);
        at += 1;
        next += 1;
        let least = precision.unwrap_or(1);
        let zero = flags.contains(&b'0') && !flags.contains(&b'-');
        let sign = |n: f64| {
            if n < 0.0 || (n == 0.0 && n.is_sign_negative()) {
                "-"
            } else if flags.contains(&b'+') {
                "+"
            } else if flags.contains(&b' ') {
                " "
            } else {
                ""
            }
        };
        let (head, body): (&str, Vec<u8>) = match kind {
            b'd' | b'i' => {
                let n = args.num(vm, next)? as i64;
                let digits = n.unsigned_abs().to_string();
                let digits = format!("{digits:0>least$}");
                (sign(if n < 0 { -1.0 } else { 1.0 }), digits.into_bytes())
            }
            b'u' | b'o' | b'x' | b'X' => {
                let n = args.num(vm, next)? as i64;
                let digits = match kind {
                    b'u' => (n as u64).to_string(),
                    b'o' => format!("{n:o}"),
                    b'x' => format!("{n:x}"),
                    _ => format!("{n:X}"),
                };
                ("", format!("{digits:0>least$}").into_bytes())
            }
            b'c' => ("", vec![args.num(vm, next)? as u8]),
            b'e' | b'E' | b'f' | b'g' | b'G' => {
                let n = args.num(vm, next)?;
                let mut body = float(n.abs(), kind.to_ascii_lowercase(), precision.unwrap_or(6));
                if kind.is_ascii_uppercase() {
                    body.make_ascii_uppercase();
                }
                (sign(n), body.into_bytes())
            }
            b'q' => {
                let value = args.str(vm, next)?;
                let mut quoted = vec![b'"'];
                for &b in value.iter() {
                    match b {
                        b'"' | b'\\' | b'\n' => quoted.extend([b'\\', b]),
                        b'\r' => quoted.extend(b"\\r"),
                        0 => quoted.extend(b"\\000"),
                        other => quoted.push(other),
                    }
                }
                quoted.push(b'"');
                ("", quoted)
            }
            b's' => {
                let value = args.str(vm, next)?;
                let end = precision.unwrap_or(value.len()).min(value.len());
                ("", value[..end].to_vec())
            }
            other => {
                return vm.error(format!(
                    "invalid option '%{}' to 'format'",
                    char::from(other)
                ))
            }
        };
        let fill = width.saturating_sub(head.len() + body.len());
        let numeric = !matches!(kind, b's' | b'q' | b'c');
        if zero && numeric {
            out.extend(head.bytes());
            out.extend(std::iter::repeat_n(b'0', fill));
            out.extend(body);
        } else if flags.contains(&b'-') {
            out.extend(head.bytes());
            out.extend(body);
            out.extend(std::iter::repeat_n(b' ', fill));
        } else {
            out.extend(std::iter::repeat_n(b' ', fill));
            out.extend(head.bytes());
            out.extend(body);
        }
        vm.need(out.len())?;
    }
    text(vm, out)
}

/// A number of 0 or more as C's `%e`, `%f` or `%g` writes it.
fn float(n: f64, kind: u8, precision: usize) -> String {
    if !n.is_finite() {
        return if n.is_nan() { "nan" } else { "inf" }.into();
    }
    let scientific = |digits: usize| {
        let text = format!("{n:.digits$e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let exponent: i32 = exponent.parse().unwrap_or(0);
        let sign = if exponent < 0 { '-' } else { '+' };
        (
            mantissa.to_string(),
            exponent,
            format!("e{sign}{:02}", exponent.abs()),
        )
    };
    match kind {
        b'f' => format!("{n:.precision$}"),
        b'e' => {
            let (mantissa, _, tail) = scientific(precision);
            mantissa + &tail
        }
        _ => {
            let digits = precision.max(1);
            let (mantissa, exponent, tail) = scientific(digits - 1);
            let trim = |text: String| {
                if text.contains('.') {
                    text.trim_end_matches('0').trim_end_matches('.').to_string()
                } else {
                    text
                }
            };
            if exponent < -4 || exponent >= digits as i32 {
                trim(mantissa) + &tail
            } else {
                trim(format!(
                    "{n:.*}",
                    (digits as i32 - 1 - exponent).max(0) as usize
                ))
            }
        }
    }
}

fn table(vm: &mut Vm, host: &mut dyn Host, name: &str, args: Args) -> Res<Act> {
    let id = args.table(vm, 0)?;
    let len = vm.heap.tables.at(id).len();
    match name {
        "concat" => {
            let between = match args.get(1) {
                Value::Nil => Vec::new().into(),
                _ => args.str(vm, 1)?,
            };
            let from = args.num_or(vm, 2, 1.0)?;
            let to = args.num_or(vm, 3, len as f64)?;
            let mut out: Vec<u8> = Vec::new();
            let mut i = from;
            while i <= to {
                let value = vm.heap.tables.at(id).get(&Value::Num(i));
                let Some(bytes) = value.to_bytes() else {
                    return vm.error(format!(
                        "bad argument: string expected, got {}",
                        value.type_name()
                    ));
                };
                out.extend_from_slice(&bytes);
                if i < to {
                    out.extend_from_slice(&between);
                }
                vm.need(out.len())?;
                i += 1.0;
            }
            vm.charge(out.len() / 16 + (to - from).max(0.0) as usize);
            text(vm, out)
        }
        "getn" => num(len as f64),
        "insert" => {
            let (at, value) = match args.0.len() {
                2 => (len + 1, args.get(1)),
                3 => (args.num(vm, 1)?.max(1.0) as usize, args.get(2)),
                _ => return vm.error("bad argument: value expected, got nil"),
            };
            vm.charge(len.saturating_sub(at));
            vm.heap.fresh += 24;
            if at > len {
                vm.raw_set(id, Value::Num(at as f64), value)?;
            } else {
                vm.heap.tables.at_mut(id).insert(at, value);
            }
            Ok(Act::Values(Vec::new()))
        }
        "maxn" => {
            let table = vm.heap.tables.at(id);
            let mut best = 0.0f64;
            let mut key = Value::Nil;
            let mut walked = 0;
            while let Some(Some((next, _))) = table.next(&key) {
                if let Value::Num(n) = next {
                    best = best.max(n);
                }
                key = next;
                walked += 1;
            }
            vm.charge(walked);
            num(best)
        }
        "remove" => {
            let at = args.num_or(vm, 1, len as f64)?;
            if len == 0 || at < 1.0 || at > len as f64 {
                return Ok(Act::Values(Vec::new()));
            }
            vm.charge(len - at as usize);
            one(vm.heap.tables.at_mut(id).remove(at as usize))
        }
        _ => {
            sort(vm, host, id, len, args.get(1))?;
            Ok(Act::Values(Vec::new()))
        }
    }
}

/// `table.sort`: a heap sort in the table itself, so a test that errors or lies loses no entry.
fn sort(vm: &mut Vm, host: &mut dyn Host, id: u32, len: usize, test: Value) -> Res<()> {
    let get = |vm: &Vm, i: usize| vm.heap.tables.at(id).get(&Value::Num(i as f64 + 1.0));
    let set = |vm: &mut Vm, i: usize, value: Value| {
        vm.heap
            .tables
            .at_mut(id)
            .set(Value::Num(i as f64 + 1.0), value);
    };
    let mut sink = |vm: &mut Vm, mut at: usize, end: usize| -> Res<()> {
        loop {
            let mut child = at * 2 + 1;
            if child >= end {
                return Ok(());
            }
            let mut big = get(vm, child);
            if child + 1 < end {
                let other = get(vm, child + 1);
                if less(vm, host, &test, &big, &other)? {
                    big = other;
                    child += 1;
                }
            }
            let own = get(vm, at);
            if !less(vm, host, &test, &own, &big)? {
                return Ok(());
            }
            set(vm, at, big);
            set(vm, child, own);
            at = child;
        }
    };
    for start in (0..len / 2).rev() {
        sink(vm, start, len)?;
    }
    for end in (1..len).rev() {
        let (first, last) = (get(vm, 0), get(vm, end));
        set(vm, 0, last);
        set(vm, end, first);
        sink(vm, 0, end)?;
    }
    Ok(())
}

fn less(vm: &mut Vm, host: &mut dyn Host, test: &Value, a: &Value, b: &Value) -> Res<bool> {
    vm.charge(2);
    if test.is_nil() {
        return match (a, b) {
            (Value::Num(x), Value::Num(y)) => Ok(x < y),
            (Value::Str(x), Value::Str(y)) => Ok(x < y),
            _ => {
                let handler = vm.meta(a, "__lt");
                if handler.is_nil() {
                    return vm.error(format!(
                        "attempt to compare __lt on {} and {}",
                        a.type_name(),
                        b.type_name()
                    ));
                }
                let result = vm.call_now(host, handler, vec![a.clone(), b.clone()])?;
                Ok(result.first().is_some_and(Value::truthy))
            }
        };
    }
    let result = vm.call_now(host, test.clone(), vec![a.clone(), b.clone()])?;
    Ok(result.first().is_some_and(Value::truthy))
}
