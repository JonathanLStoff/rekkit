use super::projectile::{self, Plain};
use balkons_weaponmod::flight::Kind;
use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::CannonBall, Plain);
}

pub fn register_renderers(_: &mut RegisterEntityRenderersEvent<'_>) {}
