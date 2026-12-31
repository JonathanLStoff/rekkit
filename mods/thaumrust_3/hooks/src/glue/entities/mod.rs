use mod_api::*;

pub mod at_rest;
mod attribute_rows;
mod credit;
pub mod falling_goo;
pub mod golems;
pub mod mobs;
pub mod projectiles;
mod shard_fade;
pub mod special_items;
mod voice;

pub(crate) fn must_set(now: Option<f64>, value: f64) -> bool {
    now.is_none_or(|now| (now - value).abs() > 1e-6)
}

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    attribute_rows::register(r);
    projectiles::register(r, ctx);
    golems::register(r, ctx);
    mobs::register(r, ctx);
}
