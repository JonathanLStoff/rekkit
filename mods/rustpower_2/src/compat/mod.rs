//! BuildRust compatibility layer for RustPower 2.
//!
//! Mirrors `com.eloraam.redpower.compat`:
//! - `TileBlueEngine`: Blulectric Engine converting Blutricity to BuildRust MJ.
//! - Sided power delivery at `rotation ^ 1`.

pub mod engine;

pub use engine::*;
