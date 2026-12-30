//! Glue for the items: one file per module.

pub mod attack_wands;
pub mod casting_wand;
pub mod essentia;
pub mod essentia_jar;
pub mod golem_cores;
pub mod research_items;
pub mod tools;
pub mod use_items;
pub mod wand_draw;
pub mod world_wands;
pub mod worn;
pub mod worn_draw;

use mod_api::*;

/// Calls every item module's `register`.
pub fn register(r: &mut dyn Registrar) {
    attack_wands::register(r);
    casting_wand::register(r);
    essentia::register(r);
    essentia_jar::register(r);
    golem_cores::register(r);
    research_items::register(r);
    tools::register(r);
    use_items::register(r);
    wand_draw::register(r);
    world_wands::register(r);
    worn::register(r);
}
