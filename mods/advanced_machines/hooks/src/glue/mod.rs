//! What stands between the engine and the `advanced_machines` crate.

pub mod effects;
pub mod machines;
mod screen;
mod wrench;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    wrench::register(r);
    effects::register(r);
}
