//! The mod's hooks, one file for each kind of block.

mod carried;
mod cells;
mod conduits;
mod dynamos;
mod fluid_machines;
pub mod fluids;
mod growers;
mod machines;
mod screens;
mod sides;
mod tanks;
mod tesseracts;
mod tools;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    dynamos::register(r);
    cells::register(r);
    conduits::register(r);
    fluid_machines::register(r);
    tanks::register(r);
    tesseracts::register(r);
    fluids::register(r);
    growers::register(r);
    tools::register(r);
    carried::register(r);
}

pub fn stopped() {
    tesseracts::stopped();
}
