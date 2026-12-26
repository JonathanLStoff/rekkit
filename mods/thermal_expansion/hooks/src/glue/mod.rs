//! The mod's hooks, one file for each kind of block.

mod cells;
mod dynamos;
mod machines;
mod screens;
mod sides;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    dynamos::register(r);
    cells::register(r);
}
