//! Souls collected when a mob dies.

use mod_api::*;

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// A mob or player is about to die.
pub fn living_death(_: &mut dyn ServerHost, _: &mut LivingDeathEvent<'_>) -> Flow {
    Flow::Continue
}
