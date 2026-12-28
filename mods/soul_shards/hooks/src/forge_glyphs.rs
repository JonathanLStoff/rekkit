//! The glyphs around a soul forge.

use mod_api::*;

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// The client picked a block for a random display tick.
pub fn block_animate_tick(_: &mut dyn ClientHost, _: &mut BlockAnimateTickEvent<'_>) {}
