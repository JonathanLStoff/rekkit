//! Energy Units between mods: InrustrialCraft 2's `IEnergySink`. Each mod compiles its own copy of
//! this file; the engine matches the copies by the trait's shape.

use crate::Game;
use mod_api::{Capability, CapabilityKey, ItemCapabilityKey, ServerHost};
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

pub const EU: CapabilityKey<dyn EuTile> = CapabilityKey::extension("inrustrialcraft_2:eu");

/// The machine at `pos`, as its own `side` sees it.
pub fn tile(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<Capability<dyn EuTile>> {
    let side = crate::game::face(side);
    game.level.capability(game.host, &EU, pos, Some(side))
}

pub fn give(game: &mut Game, pos: [i32; 3], sides: &[Direction], packet: i32) -> i32 {
    if packet <= 0 {
        return 0;
    }
    for &side in sides {
        let step = side.offset();
        let there = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
        let Some(sink) = tile(game, there, side.opposite()) else {
            continue;
        };
        if sink.takes(game.host) && sink.demand(game.host) > 0 {
            return packet - sink.inject(game.host, packet);
        }
    }
    0
}

/// An item that takes or gives EU, as one stack place holds it (IC2's electric items). The handler is
/// asked per place: a place answers for the stack it holds.
#[mod_api::extension]
pub trait EuItem: Send + Sync {
    /// Takes up to `energy` at `tier` into the stack and returns what it took (`charge`).
    fn charge(&self, host: &mut dyn ServerHost, energy: i32, tier: i32, simulate: bool) -> i32;
    /// Gives up to `room` at `tier` out of the stack and returns what it gave (`discharge`).
    fn discharge(&self, host: &mut dyn ServerHost, room: i32, tier: i32, simulate: bool) -> i32;
}

pub const EU_ITEM: ItemCapabilityKey<dyn EuItem> =
    ItemCapabilityKey::extension("inrustrialcraft_2:eu_item");

#[mod_api::extension]
pub trait EuStorage: Send + Sync {
    fn stored(&self, host: &mut dyn ServerHost) -> i32;
    fn capacity(&self, host: &mut dyn ServerHost) -> i32;
    fn set_stored(&self, host: &mut dyn ServerHost, energy: i32);
}

pub const EU_STORAGE: CapabilityKey<dyn EuStorage> =
    CapabilityKey::extension("inrustrialcraft_2:eu_storage");

pub fn storage(game: &mut Game, pos: [i32; 3]) -> Option<Capability<dyn EuStorage>> {
    game.level.capability(game.host, &EU_STORAGE, pos, None)
}
