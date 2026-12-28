//! The soul shard item.

use mod_api::*;

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// An anvil made its result.
pub fn anvil_update(_: HostSide, _: &mut AnvilUpdateEvent<'_>) -> Flow {
    Flow::Continue
}
