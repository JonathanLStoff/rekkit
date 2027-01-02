pub mod ammo;
pub mod bow;
pub mod crossbow;
pub mod projectile;
pub mod shot_render;

use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    bow::register(r);
    crossbow::register(r);
    projectile::register(r);
}
