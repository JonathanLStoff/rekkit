//! Energy Units between mods: IndustrialCraft 2's `IEnergySink`. Each mod compiles its own copy of
//! this file; the engine matches the copies by the trait's shape.

use crate::Game;
use mod_api::{Capability, CapabilityKey, ServerHost};
use rekkit_core::side::Direction;

/// A block that takes EU or gives it: cables join both. The side it is asked for is the one the
/// energy comes in by.
#[mod_api::extension]
pub trait EuTile: Send + Sync {
    /// Whether it takes energy by this side (`acceptsEnergyFrom`).
    fn takes(&self, host: &mut dyn ServerHost) -> bool;
    /// How much more it wants (`demandsEnergy`).
    fn demand(&self, host: &mut dyn ServerHost) -> i32;
    /// Takes one packet and returns what it left (`injectEnergy`). A packet over what the block
    /// stands destroys it, and nothing is left.
    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32;
}

pub const EU: CapabilityKey<dyn EuTile> = CapabilityKey::extension("industrialcraft_2:eu");

/// The machine at `pos`, as its own `side` sees it.
pub fn tile(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<Capability<dyn EuTile>> {
    let side = crate::game::face(side);
    game.level.capability(game.host, &EU, pos, Some(side))
}
