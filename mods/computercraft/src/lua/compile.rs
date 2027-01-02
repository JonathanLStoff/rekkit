//! Syntax tree to instructions.

use super::ast::*;
use super::code::{Capture, Op, Proto, OPEN};
use super::value::{Str, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// Locals and values being worked on of one function together.
const MAX_SLOTS: u32 = 60_000;

type Res<T> = Result<T, String>;

struct Compiler {
    proto: Proto,
    /// The slot of every local, by the parser's number.
    slot_of: Vec<u16>,
    captured: Vec<bool>,
    consts: HashMap<Vec<u8>, u32>,
    /// Slots in use now, and values above the locals.
    slots: u32,
    depth: u32,
    line: u32,
    /// The jumps out of each loop around.
    breaks: Vec<Vec<usize>>,
}

/// Compiles a parsed function; `source` is the chunk's name for error messages.
pub fn compile(func: &Func, source: &Arc<str>) -> Res<Proto> {
    let mut c = Compiler {
        proto: Proto {
            params: func.params.len() as u16,
            vararg: func.vararg,
            source: source.clone(),
            ..Proto::default()
        },
        slot_of: vec![0; func.captured.len()],
        captured: func.captured.clone(),
        consts: HashMap::new(),
        slots: 0,
        depth: 0,
        line: func.line,
        breaks: Vec::new(),
    };
    // The depth of the working values is counted from the locals' end, which is only known at the end: every place is
    // patched then.
    for &param in &func.params {
        let slot = c.take_slot(param)?;
        if c.captured[param] {
            c.emit(Op::Get(slot));
            c.emit(Op::NewCell(slot));
        }
    }
    c.block(&func.body)?;
    c.emit_at(Op::Return(0), 0);
    let base = c.proto.slots;
    for op in &mut c.proto.code {
        match op {
            Op::SetAt(at) | Op::SetList { at, .. } | Op::Call { at, .. } | Op::Return(at) => {
                *at += base
            }
            _ => {}
        }
    }
    Ok(c.proto)
}

impl Compiler {
    fn emit(&mut self, op: Op) -> usize {
        self.proto.code.push(op);
        self.proto.lines.push(self.line);
        self.proto.code.len() - 1
    }

    fn emit_at(&mut self, op: Op, line: u32) -> usize {
        if line != 0 {
            self.line = line;
        }
        self.emit(op)
    }

    fn here(&self) -> usize {
        self.proto.code.len()
    }

    /// Lets the jump at `jump` go to the next instruction.
    fn land(&mut self, jump: usize) {
        let to = self.here() as u32;
        match &mut self.proto.code[jump] {
            Op::Jump(t) | Op::JumpIfNot(t) | Op::JumpIfNotKeep(t) | Op::JumpIfKeep(t) => *t = to,
            Op::ForTest { out, .. } => *out = to,
            _ => {}
        }
    }

    fn take_slot(&mut self, local: usize) -> Res<u16> {
        let slot = self.hidden_slot()?;
        self.slot_of[local] = slot;
        Ok(slot)
    }

    fn hidden_slot(&mut self) -> Res<u16> {
        if self.slots >= 200 {
            return Err(format!(
                "[string \"{}\"]:{}: too many local variables",
                self.proto.source, self.line
            ));
        }
        self.slots += 1;
        self.proto.slots = self.proto.slots.max(self.slots as u16);
        Ok(self.slots as u16 - 1)
    }

    /// Counts values pushed; a function that needs too many is refused.
    fn push(&mut self, n: u32) -> Res<()> {
        self.depth += n;
        if self.depth > MAX_SLOTS {
            return Err(format!(
                "[string \"{}\"]:{}: function or expression too complex",
                self.proto.source, self.line
            ));
        }
        Ok(())
    }

    fn constant(&mut self, value: Value) -> u32 {
        let key = match &value {
            Value::Str(text) => [b"s", &text[..]].concat(),
            Value::Num(n) => [b"n", &n.to_bits().to_le_bytes()[..]].concat(),
            _ => Vec::new(),
        };
        if let Some(&i) = self.consts.get(&key) {
            return i;
        }
        self.proto.consts.push(value);
        let i = self.proto.consts.len() as u32 - 1;
        self.consts.insert(key, i);
        i
    }

    fn string(&mut self, text: &Str) -> u32 {
        self.constant(Value::Str(text.clone()))
    }

    fn block(&mut self, body: &[Stat]) -> Res<()> {
        let slots = self.slots;
        for stat in body {
            self.stat(stat)?;
        }
        self.slots = slots;
        Ok(())
    }

    /// Pops the top into a local that begins here.
    fn begin_local(&mut self, local: usize) -> Res<()> {
        let slot = self.take_slot(local)?;
        self.store_new(local, slot);
        Ok(())
    }

    fn store_new(&mut self, local: usize, slot: u16) {
        self.emit(if self.captured[local] {
            Op::NewCell(slot)
        } else {
            Op::Set(slot)
        });
        self.depth -= 1;
    }

    fn set_local(&mut self, local: usize) {
        let slot = self.slot_of[local];
        self.emit(if self.captured[local] {
            Op::CellSet(slot)
        } else {
            Op::Set(slot)
        });
        self.depth -= 1;
    }

    fn loop_body(&mut self, body: &[Stat]) -> Res<()> {
        self.breaks.push(Vec::new());
        self.block(body)
    }

    fn end_loop(&mut self) {
        for jump in self.breaks.pop().unwrap_or_default() {
            self.land(jump);
        }
    }

    fn stat(&mut self, stat: &Stat) -> Res<()> {
        match stat {
            Stat::Local(names, values) => {
                self.values(values, names.len())?;
                // The slots go in order, the values come off the stack last first.
                let slots: Vec<u16> = names
                    .iter()
                    .map(|&n| self.take_slot(n))
                    .collect::<Res<_>>()?;
                for (&name, slot) in names.iter().zip(slots).rev() {
                    self.store_new(name, slot);
                }
            }
            Stat::LocalFunction(name, func) => {
                let slot = self.take_slot(*name)?;
                if self.captured[*name] {
                    // The function sees itself: its box is there before it.
                    self.emit(Op::Nil);
                    self.emit(Op::NewCell(slot));
                }
                self.closure(func)?;
                self.set_local(*name);
            }
            Stat::Assign(targets, values) => self.assign(targets, values)?,
            Stat::Call(call) => self.call(call, 0)?,
            Stat::Do(body) => self.block(body)?,
            Stat::While(test, body) => {
                let top = self.here() as u32;
                self.expr(test)?;
                let out = self.emit(Op::JumpIfNot(0));
                self.depth -= 1;
                self.loop_body(body)?;
                self.emit(Op::Jump(top));
                self.land(out);
                self.end_loop();
            }
            Stat::Repeat(body, test) => {
                let top = self.here() as u32;
                let slots = self.slots;
                self.breaks.push(Vec::new());
                for stat in body {
                    self.stat(stat)?;
                }
                self.expr(test)?;
                self.emit(Op::JumpIfNot(top));
                self.depth -= 1;
                self.slots = slots;
                self.end_loop();
            }
            Stat::If(arms, other) => {
                let mut ends = Vec::new();
                for (test, body) in arms {
                    self.expr(test)?;
                    let next = self.emit(Op::JumpIfNot(0));
                    self.depth -= 1;
                    self.block(body)?;
                    ends.push(self.emit(Op::Jump(0)));
                    self.land(next);
                }
                if let Some(body) = other {
                    self.block(body)?;
                }
                for end in ends {
                    self.land(end);
                }
            }
            Stat::For(name, from, to, step, body, line) => {
                let slots = self.slots;
                self.expr(from)?;
                self.expr(to)?;
                match step {
                    Some(step) => self.expr(step)?,
                    None => {
                        let one = self.constant(Value::Num(1.0));
                        self.emit(Op::Const(one));
                        self.push(1)?;
                    }
                }
                let slot = self.hidden_slot()?;
                self.hidden_slot()?;
                self.hidden_slot()?;
                for i in (0..3).rev() {
                    self.emit_at(Op::Set(slot + i), *line);
                    self.depth -= 1;
                }
                self.emit(Op::ForPrep(slot));
                let top = self.here() as u32;
                let test = self.emit(Op::ForTest { slot, out: 0 });
                self.push(1)?;
                self.begin_local(*name)?;
                self.loop_body(body)?;
                self.emit_at(Op::ForStep(slot), *line);
                self.emit(Op::Jump(top));
                self.land(test);
                self.end_loop();
                self.slots = slots;
            }
            Stat::ForIn(names, values, body, line) => {
                let slots = self.slots;
                self.values(values, 3)?;
                let slot = self.hidden_slot()?;
                self.hidden_slot()?;
                self.hidden_slot()?;
                for i in (0..3).rev() {
                    self.emit_at(Op::Set(slot + i), *line);
                    self.depth -= 1;
                }
                let top = self.here() as u32;
                let at = self.depth as u16;
                for i in 0..3 {
                    self.emit(Op::Get(slot + i));
                }
                self.emit(Op::Call {
                    at,
                    args: 2,
                    rets: names.len() as u16,
                });
                self.push(names.len() as u32)?;
                let own: Vec<u16> = names
                    .iter()
                    .map(|&n| self.take_slot(n))
                    .collect::<Res<_>>()?;
                for (&name, slot) in names.iter().zip(&own).skip(1).rev() {
                    self.store_new(name, *slot);
                }
                self.emit(Op::Dup);
                self.emit(Op::Set(slot + 2));
                self.store_new(names[0], own[0]);
                self.emit(Op::Get(slot + 2));
                self.emit(Op::Nil);
                self.emit(Op::Ne);
                let out = self.emit(Op::JumpIfNot(0));
                self.loop_body(body)?;
                self.emit_at(Op::Jump(top), *line);
                self.land(out);
                self.end_loop();
                self.slots = slots;
            }
            Stat::Return(values, line) => {
                let at = self.depth;
                self.line = *line;
                self.open_values(values)?;
                self.emit(Op::Return(at as u16));
                self.depth = at;
            }
            Stat::Break => {
                let jump = self.emit(Op::Jump(0));
                if let Some(breaks) = self.breaks.last_mut() {
                    breaks.push(jump);
                }
            }
        }
        Ok(())
    }

    fn assign(&mut self, targets: &[Expr], values: &[Expr]) -> Res<()> {
        // The tables and keys first, then the values, then the writes from the last to the first.
        let mut places = Vec::new();
        for target in targets {
            places.push(self.depth);
            if let ExprKind::Index(of, key) = &target.kind {
                self.expr(of)?;
                self.expr(key)?;
            }
        }
        let below = self.depth;
        self.values(values, targets.len())?;
        for (target, place) in targets.iter().zip(places).rev() {
            self.line = target.line;
            match &target.kind {
                ExprKind::Local(id) => self.set_local(*id),
                ExprKind::Up(up) => {
                    self.emit(Op::UpSet(*up as u16));
                    self.depth -= 1;
                }
                ExprKind::Global(name) => {
                    let name = self.string(name);
                    self.emit(Op::GlobalSet(name));
                    self.depth -= 1;
                }
                _ => {
                    self.emit(Op::SetAt(place as u16));
                    self.depth -= 1;
                }
            }
        }
        let first = targets
            .iter()
            .filter(|t| matches!(t.kind, ExprKind::Index(..)))
            .count() as u32
            * 2;
        if first > 0 {
            self.emit(Op::Pop(first as u16));
        }
        self.depth = below - first;
        Ok(())
    }

    /// Leaves exactly `want` values.
    fn values(&mut self, values: &[Expr], want: usize) -> Res<()> {
        for (i, value) in values.iter().enumerate() {
            let last = i + 1 == values.len();
            if last && want > i && is_open(value) {
                self.many(value, (want - i) as u16)?;
                return Ok(());
            }
            self.expr(value)?;
            if i >= want {
                self.emit(Op::Pop(1));
                self.depth -= 1;
            }
        }
        for _ in values.len()..want {
            self.emit(Op::Nil);
            self.push(1)?;
        }
        Ok(())
    }

    /// Pushes a list whose last call or `...` gives all it has. Returns the count, or OPEN.
    fn open_values(&mut self, values: &[Expr]) -> Res<u16> {
        for (i, value) in values.iter().enumerate() {
            if i + 1 == values.len() && is_open(value) {
                self.many(value, OPEN)?;
                return Ok(OPEN);
            }
            self.expr(value)?;
        }
        Ok(values.len() as u16)
    }

    /// A call or `...` that leaves `rets` values. An open count adds nothing to the counted depth.
    fn many(&mut self, expr: &Expr, rets: u16) -> Res<()> {
        if let ExprKind::Vararg = expr.kind {
            self.emit_at(Op::Vararg(rets), expr.line);
            return self.push(if rets == OPEN { 0 } else { u32::from(rets) });
        }
        self.call(expr, rets)
    }

    fn call(&mut self, call: &Expr, rets: u16) -> Res<()> {
        let at = self.depth;
        let (args, own) = match &call.kind {
            ExprKind::Call(func, args) => {
                self.expr(func)?;
                (args, 0)
            }
            ExprKind::Method(of, name, args) => {
                self.expr(of)?;
                let name = self.string(name);
                self.emit_at(Op::Method(name), call.line);
                self.push(1)?;
                (args, 1)
            }
            _ => return self.expr(call),
        };
        let n = self.open_values(args)?;
        self.emit_at(
            Op::Call {
                at: at as u16,
                args: if n == OPEN { OPEN } else { n + own },
                rets,
            },
            call.line,
        );
        self.depth = at;
        self.push(if rets == OPEN { 0 } else { u32::from(rets) })
    }

    fn closure(&mut self, func: &Func) -> Res<()> {
        let mut proto = compile(func, &self.proto.source)?;
        proto.ups = func
            .ups
            .iter()
            .map(|up| match up {
                UpSource::Local(id) => Capture::Slot(self.slot_of[*id]),
                UpSource::Up(up) => Capture::Up(*up as u16),
            })
            .collect();
        self.proto.protos.push(Arc::new(proto));
        let i = self.proto.protos.len() as u32 - 1;
        self.emit(Op::Closure(i));
        self.push(1)
    }

    /// Pushes one value.
    fn expr(&mut self, expr: &Expr) -> Res<()> {
        self.line = expr.line;
        let op = match &expr.kind {
            ExprKind::Nil => Op::Nil,
            ExprKind::True => Op::True,
            ExprKind::False => Op::False,
            ExprKind::Num(n) => Op::Const(self.constant(Value::Num(*n))),
            ExprKind::Str(text) => Op::Const(self.string(text)),
            ExprKind::Vararg => Op::Vararg(1),
            ExprKind::Local(id) if self.captured[*id] => Op::CellGet(self.slot_of[*id]),
            ExprKind::Local(id) => Op::Get(self.slot_of[*id]),
            ExprKind::Up(up) => Op::UpGet(*up as u16),
            ExprKind::Global(name) => Op::GlobalGet(self.string(name)),
            ExprKind::Paren(inner) => return self.expr(inner),
            ExprKind::Call(..) | ExprKind::Method(..) => return self.call(expr, 1),
            ExprKind::Function(func) => return self.closure(func),
            ExprKind::Index(of, key) => {
                self.expr(of)?;
                if let ExprKind::Str(name) = &key.kind {
                    let name = self.string(name);
                    self.emit_at(Op::IndexConst(name), expr.line);
                    return Ok(());
                }
                self.expr(key)?;
                self.emit_at(Op::Index, expr.line);
                self.depth -= 1;
                return Ok(());
            }
            ExprKind::Un(op, of) => {
                self.expr(of)?;
                let op = match op {
                    UnOp::Neg => Op::Neg,
                    UnOp::Not => Op::Not,
                    UnOp::Len => Op::Len,
                };
                self.emit_at(op, expr.line);
                return Ok(());
            }
            ExprKind::Bin(op, a, b) => return self.binary(*op, a, b, expr.line),
            ExprKind::Table(fields) => return self.table(fields, expr.line),
        };
        self.emit(op);
        self.push(1)
    }

    fn binary(&mut self, op: BinOp, a: &Expr, b: &Expr, line: u32) -> Res<()> {
        self.expr(a)?;
        if matches!(op, BinOp::And | BinOp::Or) {
            let jump = self.emit(if op == BinOp::And {
                Op::JumpIfNotKeep(0)
            } else {
                Op::JumpIfKeep(0)
            });
            self.depth -= 1;
            self.expr(b)?;
            self.land(jump);
            return Ok(());
        }
        if op == BinOp::Concat {
            // `a..b..c` is one instruction.
            let mut parts = 2;
            let mut right = b;
            while let ExprKind::Bin(BinOp::Concat, l, r) = &right.kind {
                self.expr(l)?;
                parts += 1;
                right = r;
            }
            self.expr(right)?;
            self.emit_at(Op::Concat(parts), line);
            self.depth -= u32::from(parts) - 1;
            return Ok(());
        }
        self.expr(b)?;
        let op = match op {
            BinOp::Add => Op::Add,
            BinOp::Sub => Op::Sub,
            BinOp::Mul => Op::Mul,
            BinOp::Div => Op::Div,
            BinOp::Mod => Op::Mod,
            BinOp::Pow => Op::Pow,
            BinOp::Eq => Op::Eq,
            BinOp::Ne => Op::Ne,
            BinOp::Lt => Op::Lt,
            BinOp::Le => Op::Le,
            BinOp::Gt => Op::Gt,
            _ => Op::Ge,
        };
        self.emit_at(op, line);
        self.depth -= 1;
        Ok(())
    }

    fn table(&mut self, fields: &[Field], line: u32) -> Res<()> {
        let at = self.depth;
        self.emit_at(Op::NewTable, line);
        self.push(1)?;
        let mut next = 1;
        let mut waiting = 0;
        for (i, field) in fields.iter().enumerate() {
            match field {
                Field::Item(value) if i + 1 == fields.len() && is_open(value) => {
                    self.many(value, OPEN)?;
                    waiting = 1;
                }
                Field::Item(value) => {
                    self.expr(value)?;
                    waiting += 1;
                    if waiting == 50 {
                        self.flush(at, &mut next, &mut waiting);
                    }
                }
                Field::Pair(key, value) => {
                    self.flush(at, &mut next, &mut waiting);
                    self.emit(Op::Dup);
                    self.push(1)?;
                    self.expr(key)?;
                    self.expr(value)?;
                    self.emit_at(Op::SetAt(at as u16 + 1), key.line);
                    self.emit(Op::Pop(2));
                    self.depth -= 3;
                }
            }
        }
        self.flush(at, &mut next, &mut waiting);
        Ok(())
    }

    fn flush(&mut self, at: u32, next: &mut u32, waiting: &mut u32) {
        if *waiting > 0 {
            self.emit(Op::SetList {
                at: at as u16,
                from: *next,
            });
            *next += *waiting;
            *waiting = 0;
            self.depth = at + 1;
        }
    }
}

/// Whether an expression may give more than one value.
fn is_open(expr: &Expr) -> bool {
    matches!(
        expr.kind,
        ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Vararg
    )
}
