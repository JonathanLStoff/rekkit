//! The energy store of a block that takes RF and MJ.

use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Other;
use rekkit_hooks::power::{MjReceiver, MjStore};
use rekkit_hooks::rf::{RfReceiver, RfStore};

/// Where the block entity keeps its RF.
pub(crate) const ENERGY: &str = "energy";
/// RF in a Minecraft Joule.
const RF_PER_MJ: f64 = 10.0;

pub(crate) fn energy(nbt: &Compound) -> i32 {
    match nbt.get(&ENERGY.into()) {
        Some(Tag::Int(rf)) => *rf,
        _ => 0,
    }
}

/// The energy a block takes, as RF or as MJ, kept as RF. It gives none out.
pub(crate) struct Store {
    pub at: BlockSide,
    pub capacity: i32,
    pub max_in: i32,
}

impl Store {
    fn with<R>(&self, host: &mut dyn ServerHost, f: impl FnOnce(&mut Other) -> R) -> Option<R> {
        Game::at(host, self.at.level).native_with_mod_block_entity(self.at.pos, f)
    }
}

impl MjReceiver for Store {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let stored = self.with(host, |entity| energy(&entity.nbt)).unwrap_or(0);
        MjStore {
            stored: f64::from(stored) / RF_PER_MJ,
            capacity: f64::from(self.capacity) / RF_PER_MJ,
            min_in: 0.0,
            max_in: f64::from(self.max_in) / RF_PER_MJ,
        }
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        let brought = ((mj * RF_PER_MJ).round() as i32).clamp(0, self.max_in);
        self.with(host, |entity| {
            let stored = (energy(&entity.nbt) + brought).min(self.capacity);
            entity.nbt.insert(ENERGY.into(), Tag::Int(stored));
        });
    }
}

impl RfReceiver for Store {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let stored = self.with(host, |entity| energy(&entity.nbt)).unwrap_or(0);
        RfStore {
            stored: stored.max(0) as u64,
            capacity: self.capacity as u64,
            max_receive: self.max_in as u64,
            max_extract: 0,
        }
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let brought = rf.min(self.max_in as u64) as i32;
        let took = self.with(host, |entity| {
            let stored = energy(&entity.nbt);
            let took = brought.min(self.capacity - stored).max(0);
            if !simulate {
                entity.nbt.insert(ENERGY.into(), Tag::Int(stored + took));
            }
            took as u64
        });
        took.unwrap_or(0)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}
