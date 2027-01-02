//! A Lua 5.1 machine for untrusted programs: no Rust stack for Lua calls, counted instructions, bounded memory. The
//! error texts are those of LuaJ, which the original runs on.

mod ast;
mod code;
mod compile;
mod lex;
mod lib;
mod parse;
mod pattern;
mod value;
mod vm;

pub use value::{number_text, s, Str, Table, Value};
pub use vm::{Exit, Host, Raise, Res, Status, Vm, HOST};
