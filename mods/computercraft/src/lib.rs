//! ComputerCraft domain logic: computers, the Lua machine their programs run on, their screens and files.

pub mod computer;
pub mod files;
pub mod keys;
pub mod lua;
pub mod monitors;
pub mod peripherals;
pub mod rom;
pub mod terminal;
pub mod turtle;

/// Namespace every id of this mod is registered under.
pub const NAMESPACE: &str = "computercraft";
