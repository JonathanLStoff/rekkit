//! Glue for world generation: one file per module.

mod filling;
pub mod flat;
pub mod greatwood;
pub mod hilltop;
pub mod infused;
mod marks;
pub mod mound;
pub mod nodes;
pub mod queue;
pub mod regen;
pub mod silverwood;
pub mod tower;
pub mod villager;
pub mod villager_look;
mod waiting;

use mod_api::*;

/// Registers every world generation module.
pub fn register(r: &mut dyn Registrar) {
    flat::register(r);
    greatwood::register(r);
    hilltop::register(r);
    infused::register(r);
    mound::register(r);
    nodes::register(r);
    queue::register(r);
    silverwood::register(r);
    tower::register(r);
    villager::register(r);
    villager_look::register(r);
}
