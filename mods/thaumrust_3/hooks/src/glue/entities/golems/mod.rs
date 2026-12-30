//! Glue for the golems. `body` is what all share; their work and looks go in files of their own.

use mod_api::*;

pub mod body;
pub mod darts;
pub mod errand;
pub mod essence;
pub mod gather;
pub mod goals_common;
pub mod guard;
pub mod harvest;
pub mod lid;
pub mod provide;
pub mod render;
pub mod render_extras;
pub mod supply;
pub mod water;

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    body::register(r, ctx);
    goals_common::register(r);
    gather::register(r);
    harvest::register(r);
    provide::register(r);
    supply::register(r);
    water::register(r);
    essence::register(r);
    guard::register(r);
    darts::register(r);
    render::register(r);
}
