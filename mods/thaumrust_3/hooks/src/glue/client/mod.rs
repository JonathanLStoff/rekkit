//! Glue for the client: HUDs, held items, particles and screens.

pub mod aspect_icon;
pub mod glow;
pub mod goggles_hud;
pub mod held_items;
pub mod held_notes;
pub mod held_thaumometer;
pub mod lightning;
pub mod node_sparks;
pub mod particle_block;
pub mod particle_bore;
pub mod particle_light;
pub mod particles;
pub mod ray_texture;
pub mod screen_aspects;
pub mod wand_hud;

use mod_api::Registrar;

/// Calls every client module's `register`.
pub fn register(r: &mut dyn Registrar) {
    goggles_hud::register(r);
    held_notes::register(r);
    held_thaumometer::register(r);
    particles::register(r);
}
