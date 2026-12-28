//! Gravity Gun on the engine, run by the `gravity` crate's rules.
//!
//! Each hook only forwards to the module that owns it; the behaviour goes there.

#[derive(Default)]
pub struct GravityGun;

#[mod_api::horizon_mod]
impl mod_api::Hooks for GravityGun {}
