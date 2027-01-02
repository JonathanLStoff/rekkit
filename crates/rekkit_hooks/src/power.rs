//! Minecraft Joules between mods: BuildRust's `IPowerReceptor` and `PowerProvider`. Each mod
//! compiles its own copy of this file; the engine matches the copies by the trait's shape.

use crate::Game;
use crate::rf::{RF, RfLink, units};
use mod_api::{
    BlockEntityTypeKey, BlockSide, Capability, CapabilityKey, ENERGY, EnergyHandler, Registrar,
    ServerHost, Transaction,
};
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

pub use rekkit_core::energy::RF_PER_MJ;

struct Shared(Box<dyn MjReceiver>);

impl EnergyHandler for Shared {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        units((self.0.store(host).stored.max(0.0) * RF_PER_MJ) as u64)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        units((self.0.store(host).capacity * RF_PER_MJ) as u64)
    }

    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        let mj = self.0.store(host);
        let room = mj.max_in.min(mj.capacity - mj.stored).max(0.0);
        let taken = amount.min(units((room * RF_PER_MJ) as u64));
        let brought = f64::from(taken) / RF_PER_MJ;
        if taken == 0 || brought < mj.min_in {
            return 0;
        }
        self.0.receive(host, brought);
        taken
    }

    fn extract(&self, _: &mut dyn ServerHost, _: &Transaction, _: u32) -> u32 {
        0
    }
}

pub fn offer(
    r: &mut dyn Registrar,
    entity: &BlockEntityTypeKey,
    provider: impl Fn(&mut dyn ServerHost, BlockSide) -> Option<Box<dyn MjReceiver>>
    + Clone
    + Send
    + Sync
    + 'static,
) {
    let shared = provider.clone();
    r.block_entity_capability(&MJ, entity, provider);
    r.block_entity_capability(&ENERGY, entity, move |host, at| {
        Some(Box::new(Shared(shared(host, at)?)))
    });
}

pub enum Taker {
    Mj(Capability<dyn MjReceiver>),
    Rf(RfLink),
}

impl Taker {
    pub fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        match self {
            Self::Mj(to) => to.store(host),
            Self::Rf(to) => {
                let rf = to.store(host);
                let room = rf.capacity.saturating_sub(rf.stored);
                MjStore {
                    stored: rf.stored as f64 / RF_PER_MJ,
                    capacity: rf.capacity as f64 / RF_PER_MJ,
                    min_in: 0.0,
                    max_in: rf.max_receive.min(room) as f64 / RF_PER_MJ,
                }
            }
        }
    }

    pub fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        match self {
            Self::Mj(to) => to.receive(host, mj),
            Self::Rf(to) => {
                to.receive_rf(host, (mj * RF_PER_MJ).round() as u64, false);
            }
        }
    }
}

pub fn receiver(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<Taker> {
    let [x, y, z] = side.offset();
    let at = [pos[0] + x, pos[1] + y, pos[2] + z];
    let side = Some(crate::game::face(side.opposite()));
    if let Some(mj) = game.level.capability(game.host, &MJ, at, side) {
        return Some(Taker::Mj(mj));
    }
    if let Some(rf) = game.level.capability(game.host, &RF, at, side) {
        return Some(Taker::Rf(RfLink::Rf(rf)));
    }
    let shared = game.level.capability(game.host, &ENERGY, at, side)?;
    Some(Taker::Rf(RfLink::Energy(shared)))
}

/// A power pipe of another mod: the neighbour a power pipe treats as a pipe, not as a machine.
#[mod_api::extension]
pub trait MjConduit: Send + Sync {
    /// What this pipe still asks for through the queried face (the sum of its power queries).
    fn asked(&self, host: &mut dyn ServerHost) -> f64;
    /// Hands `mj` to the pipe through the queried face.
    fn receive(&self, host: &mut dyn ServerHost, mj: f64);
    /// Passes a request for `mj` on through the queried face.
    fn request(&self, host: &mut dyn ServerHost, mj: i32);
}

pub const MJ_CONDUIT: CapabilityKey<dyn MjConduit> = CapabilityKey::extension("rekkit:mj_conduit");

/// The power pipe of any mod next to `pos` on its `side`.
pub fn conduit(
    game: &mut Game,
    pos: [i32; 3],
    side: Direction,
) -> Option<Capability<dyn MjConduit>> {
    let [x, y, z] = side.offset();
    let at = [pos[0] + x, pos[1] + y, pos[2] + z];
    let side = crate::game::face(side.opposite());
    game.level
        .capability(game.host, &MJ_CONDUIT, at, Some(side))
}
