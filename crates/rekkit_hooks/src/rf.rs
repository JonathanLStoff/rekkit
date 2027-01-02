//! Redstone Flux (RF) between mods (Thermal Rustpansion, EnderIO, Big Reactors, Power Converters).
//! A block without RF answers with its MJ at 10 RF for 1 MJ, so both energies run every machine.

use crate::Game;
use crate::power::{MJ, MJ_CONDUIT, MjConduit, MjReceiver, RF_PER_MJ};
use mod_api::{
    BlockEntityTypeKey, BlockSide, Capability, CapabilityKey, ENERGY, EnergyHandler,
    HostTransaction, Registrar, ServerHost, Transaction,
};
use rekkit_core::side::Direction;

/// Snapshot of an RF block's buffer and transfer limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, mod_api::Wire)]
pub struct RfStore {
    pub stored: u64,
    pub capacity: u64,
    pub max_receive: u64,
    pub max_extract: u64,
}

/// A block that accepts or provides Redstone Flux (RF) on a face.
#[mod_api::extension]
pub trait RfReceiver: Send + Sync {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore;
    /// Insert up to `rf` (when `simulate == true`, returns accepted amount without mutating).
    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64;
    /// Extract up to `rf` (when `simulate == true`, returns extracted amount without mutating).
    fn extract_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64;
}

pub const RF: CapabilityKey<dyn RfReceiver> = CapabilityKey::extension("rekkit:rf");

const ENGINES: &str = "buildrust:engine_";

struct Shared(Box<dyn RfReceiver>);

pub(crate) fn units(rf: u64) -> u32 {
    u32::try_from(rf).unwrap_or(u32::MAX)
}

impl EnergyHandler for Shared {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        units(self.0.store(host).stored)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        units(self.0.store(host).capacity)
    }

    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        units(self.0.receive_rf(host, u64::from(amount), false))
    }

    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        units(self.0.extract_rf(host, u64::from(amount), false))
    }
}

pub fn offer(
    r: &mut dyn Registrar,
    entity: &BlockEntityTypeKey,
    provider: impl Fn(&mut dyn ServerHost, BlockSide) -> Option<Box<dyn RfReceiver>>
    + Clone
    + Send
    + Sync
    + 'static,
) {
    let shared = provider.clone();
    r.block_entity_capability(&RF, entity, provider);
    r.block_entity_capability(&ENERGY, entity, move |host, at| {
        Some(Box::new(Shared(shared(host, at)?)))
    });
}

fn moved(
    host: &mut dyn ServerHost,
    rf: u64,
    simulate: bool,
    by: impl FnOnce(&mut dyn ServerHost, &Transaction, u32) -> u32,
) -> u64 {
    let mut went = 0;
    let done = host.transaction(|host, tx| {
        went = by(host, tx, units(rf));
        if simulate { Err(()) } else { Ok(()) }
    });
    if simulate || done.is_ok() {
        u64::from(went)
    } else {
        0
    }
}

pub enum RfLink {
    Energy(Capability<dyn EnergyHandler>),
    Rf(Capability<dyn RfReceiver>),
    Mj(Capability<dyn MjReceiver>),
    Pipe(Capability<dyn MjConduit>),
    Engine,
}

impl RfLink {
    pub fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        match self {
            Self::Rf(to) => to.store(host),
            Self::Energy(to) => RfStore {
                stored: u64::from(to.amount(host)),
                capacity: u64::from(to.capacity(host)),
                max_receive: self.receive_rf(host, u64::MAX, true),
                max_extract: self.extract_rf(host, u64::MAX, true),
            },
            Self::Mj(to) => {
                let mj = to.store(host);
                let room = (mj.capacity - mj.stored).max(0.0);
                RfStore {
                    stored: (mj.stored.max(0.0) * RF_PER_MJ) as u64,
                    capacity: (mj.capacity * RF_PER_MJ) as u64,
                    max_receive: (mj.max_in.min(room) * RF_PER_MJ) as u64,
                    max_extract: 0,
                }
            }
            Self::Pipe(to) => {
                let wants = (to.asked(host).max(0.0) * RF_PER_MJ) as u64;
                RfStore {
                    stored: 0,
                    capacity: wants,
                    max_receive: wants,
                    max_extract: 0,
                }
            }
            Self::Engine => RfStore::default(),
        }
    }

    pub fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        if let Self::Rf(to) = self {
            return to.receive_rf(host, rf, simulate);
        }
        if let Self::Energy(to) = self {
            return moved(host, rf, simulate, |host, tx, rf| to.insert(host, tx, rf));
        }
        let taken = rf.min(self.store(host).max_receive);
        let mj = taken as f64 / RF_PER_MJ;
        if taken == 0 || matches!(self, Self::Mj(to) if to.store(host).min_in > mj) {
            return 0;
        }
        match self {
            Self::Mj(to) if !simulate => to.receive(host, mj),
            Self::Pipe(to) if !simulate => to.receive(host, mj),
            _ => {}
        }
        taken
    }

    pub fn extract_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        match self {
            Self::Rf(from) => from.extract_rf(host, rf, simulate),
            Self::Energy(from) => moved(host, rf, simulate, |host, tx, rf| {
                from.extract(host, tx, rf)
            }),
            _ => 0,
        }
    }
}

pub fn receiver(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<RfLink> {
    let [x, y, z] = side.offset();
    let at = [pos[0] + x, pos[1] + y, pos[2] + z];
    let face = Some(crate::game::face(side.opposite()));
    if let Some(rf) = game.level.capability(game.host, &RF, at, face) {
        return Some(RfLink::Rf(rf));
    }
    if game.native_block(at).starts_with(ENGINES) {
        return Some(RfLink::Engine);
    }
    if let Some(mj) = game.level.capability(game.host, &MJ, at, face) {
        return Some(RfLink::Mj(mj));
    }
    if let Some(pipe) = game.level.capability(game.host, &MJ_CONDUIT, at, face) {
        return Some(RfLink::Pipe(pipe));
    }
    let shared = game.level.capability(game.host, &ENERGY, at, face)?;
    Some(RfLink::Energy(shared))
}
