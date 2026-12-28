//! Gravity Gun on the engine, run by the `gravity` crate's rules.
//!
//! Each hook only forwards to the module that owns it; the behaviour goes there.

// The modules are laid out before the hooks that call them: drop this with the last of those.
#![allow(dead_code)]

mod flying_block;
mod gun;
mod held;
mod settings;
mod targeting;

use mod_api::*;

#[derive(Default)]
pub struct GravityGun;

#[mod_api::horizon_mod]
impl mod_api::Hooks for GravityGun {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Settings first: the other modules read them.
        settings::register(r, ctx);
        targeting::register(r, ctx);
        flying_block::register(r, ctx);
        gun::register(r, ctx);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        held::server_stopped();
    }
}
