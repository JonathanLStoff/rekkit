//! The instructions of the machine and a compiled function. A frame's stack holds its locals first, then the values
//! being worked on: an instruction's `at` is a place among those, counted from the frame's base.

use super::value::Value;
use std::sync::Arc;

/// "As many as there are": the count of an open list of arguments or results.
pub const OPEN: u16 = u16::MAX;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Nil,
    True,
    False,
    Const(u32),
    Pop(u16),
    /// Copies the top.
    Dup,
    Get(u16),
    Set(u16),
    /// Puts the top in a new box in a local's slot (a local an inner function uses).
    NewCell(u16),
    CellGet(u16),
    CellSet(u16),
    UpGet(u16),
    UpSet(u16),
    GlobalGet(u32),
    GlobalSet(u32),
    NewTable,
    /// table key -> value
    Index,
    /// table -> value, the key a constant
    IndexConst(u32),
    /// table -> table function, the key a constant (`a:b()`)
    Method(u32),
    /// Pops a value into the table and key at `at`.
    SetAt(u16),
    /// Pops everything above the table at `at` into its list, from the index on.
    SetList {
        at: u16,
        from: u32,
    },
    /// Calls the function at `at` with `args` values above it; leaves `rets` results in its place.
    Call {
        at: u16,
        args: u16,
        rets: u16,
    },
    Vararg(u16),
    Return(u16),
    Closure(u32),
    Jump(u32),
    /// Pops the test.
    JumpIfNot(u32),
    /// Keeps the test when it jumps, pops it otherwise (`and`, `or`).
    JumpIfNotKeep(u32),
    JumpIfKeep(u32),
    /// The numeric loop on the three slots from `slot` on: value, limit, step.
    ForPrep(u16),
    /// Leaves the loop when the value is past the limit, else pushes it.
    ForTest {
        slot: u16,
        out: u32,
    },
    ForStep(u16),
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat(u16),
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Neg,
    Not,
    Len,
}

/// Where a new closure takes an upvalue from.
#[derive(Debug, Clone, Copy)]
pub enum Capture {
    Slot(u16),
    Up(u16),
}

#[derive(Debug, Default)]
pub struct Proto {
    pub code: Vec<Op>,
    pub lines: Vec<u32>,
    pub consts: Vec<Value>,
    pub protos: Vec<Arc<Proto>>,
    pub ups: Vec<Capture>,
    /// The first slots; the caller's arguments go there.
    pub params: u16,
    pub vararg: bool,
    /// Slots its locals take.
    pub slots: u16,
    pub source: Arc<str>,
}
