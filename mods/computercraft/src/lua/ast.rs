//! The syntax tree of a Lua 5.1 chunk. Names are already resolved: the parser knows every scope.

use super::value::Str;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    Len,
}

/// An expression and the line it was written on, for error messages.
#[derive(Debug)]
pub struct Expr {
    pub line: u32,
    pub kind: ExprKind,
    /// How many expressions deep it goes.
    pub height: u32,
}

#[derive(Debug)]
pub enum ExprKind {
    Nil,
    True,
    False,
    Vararg,
    Num(f64),
    Str(Str),
    Local(usize),
    Up(usize),
    Global(Str),
    Index(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Method(Box<Expr>, Str, Vec<Expr>),
    Function(Box<Func>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Un(UnOp, Box<Expr>),
    /// An expression in parentheses: a call or `...` in it gives exactly one value.
    Paren(Box<Expr>),
    Table(Vec<Field>),
}

#[derive(Debug)]
pub enum Field {
    Item(Expr),
    Pair(Expr, Expr),
}

#[derive(Debug)]
pub enum Stat {
    Local(Vec<usize>, Vec<Expr>),
    LocalFunction(usize, Box<Func>),
    Assign(Vec<Expr>, Vec<Expr>),
    Call(Expr),
    Do(Vec<Stat>),
    While(Expr, Vec<Stat>),
    Repeat(Vec<Stat>, Expr),
    If(Vec<(Expr, Vec<Stat>)>, Option<Vec<Stat>>),
    /// Variable, start, limit, step; line.
    For(usize, Expr, Expr, Option<Expr>, Vec<Stat>, u32),
    ForIn(Vec<usize>, Vec<Expr>, Vec<Stat>, u32),
    Return(Vec<Expr>, u32),
    Break,
}

/// Where a closure finds one of its upvalues when it is made.
#[derive(Debug, Clone, Copy)]
pub enum UpSource {
    /// A local of the function around it.
    Local(usize),
    /// An upvalue of the function around it.
    Up(usize),
}

#[derive(Debug, Default)]
pub struct Func {
    pub params: Vec<usize>,
    pub vararg: bool,
    pub body: Vec<Stat>,
    /// For every local of the function, whether an inner function uses it.
    pub captured: Vec<bool>,
    pub ups: Vec<UpSource>,
    pub line: u32,
    /// The height of its tallest expression.
    pub height: u32,
}
