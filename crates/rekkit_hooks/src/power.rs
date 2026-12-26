//! Minecraft Joules between mods: BuildRust's `IPowerReceptor` and `PowerProvider`. Each mod
//! compiles its own copy of this file; the engine matches the copies by the trait's shape.

use crate::Game;
use mod_api::{Capability, CapabilityKey, ServerHost};
use rekkit_core::side::Direction;

/// What a machine's power buffer holds and takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, mod_api::Wire)]
pub struct MjStore {
    pub stored: f64,
    pub capacity: f64,
    /// The least one push may bring; the machine takes nothing smaller.
    pub min_in: f64,
    /// The most one push may bring.
    pub max_in: f64,
}

/// A block that takes MJ.
#[mod_api::extension]
pub trait MjReceiver: Send + Sync {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore;
    /// Adds `mj`; what does not fit is lost, as in the original.
    fn receive(&self, host: &mut dyn ServerHost, mj: f64);
}

pub const MJ: CapabilityKey<dyn MjReceiver> = CapabilityKey::extension("buildrust:mj");

/// What takes MJ next to `pos` on its `side`.
pub fn receiver(
    game: &mut Game,
    pos: [i32; 3],
    side: Direction,
) -> Option<Capability<dyn MjReceiver>> {
    let [x, y, z] = side.offset();
    let at = [pos[0] + x, pos[1] + y, pos[2] + z];
    let side = crate::game::face(side.opposite());
    game.level.capability(game.host, &MJ, at, Some(side))
}
