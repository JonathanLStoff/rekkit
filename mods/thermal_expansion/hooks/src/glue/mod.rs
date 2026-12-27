//! The mod's hooks, one file for each kind of block.

mod assembler;
mod carried;
mod cells;
mod conduits;
mod diagrams;
mod dynamos;
mod fluid_machines;
pub mod fluids;
mod growers;
pub mod keeps;
mod machines;
mod screens;
mod sides;
mod tanks;
mod tesseracts;
mod tools;

use mod_api::{ProjectileImpactEvent, Registrar, ServerHost};

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    assembler::register(r);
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
    diagrams::register(r);
}

pub fn stopped() {
    tesseracts::stopped();
    carried::stopped();
    diagrams::stopped();
}

pub fn menu_clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    carried::clicked(host, uuid, window, slot, button, mode);
    diagrams::clicked(host, uuid, window, slot, button, mode);
}

pub fn menu_closed(uuid: u128, window: i32) {
    carried::closed(uuid, window);
    diagrams::closed(uuid, window);
}

pub fn hears_projectile_impacts() -> bool {
    carried::hears()
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    carried::impact(host, event);
}
