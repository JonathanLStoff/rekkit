//! Power from outside, for the controller and for a chest that stands alone: BuildRust's MJ and IndustrialCraft's EU.

use super::{name_of, net};
use ae::power::{PER_EU, PER_MJ};
use mod_api::{BlockEntityTypeKey, BlockSide, Registrar, ServerHost};
use rekkit_hooks::eu::{EU, EuTile};
use rekkit_hooks::power::{MJ, MjReceiver, MjStore};
use rekkit_hooks::{Game, machine};

/// What a chest holds.
pub const CHEST: f32 = 3000.0;
pub const STORED: &str = "power";

struct Charged(BlockSide);

impl Charged {
    /// How much more it takes, and how much it holds at most.
    fn wants(&self, host: &mut dyn ServerHost) -> Option<[f32; 2]> {
        let mut game = Game::at(host, self.0.level);
        let id = game.native_block(self.0.pos);
        match name_of(&id)? {
            "controller" => net::wants(self.0.level.dimension_id(), self.0.pos),
            "chest" => {
                let stored = game.native_with_mod_block_entity(self.0.pos, |e| {
                    machine::get::<f32>(&e.nbt, STORED).unwrap_or(0.0)
                })?;
                Some([(CHEST - stored).max(0.0), CHEST])
            }
            _ => None,
        }
    }

    /// Takes power, and says how much was too much.
    fn add(&self, host: &mut dyn ServerHost, units: f32) -> f32 {
        let Some([wanted, _]) = self.wants(host) else {
            return units;
        };
        let taken = units.min(wanted);
        let mut game = Game::at(host, self.0.level);
        if game.native_block(self.0.pos) == super::id("controller") {
            return net::charge(self.0.level.dimension_id(), self.0.pos, units);
        }
        game.native_with_mod_block_entity(self.0.pos, |e| {
            let stored = machine::get::<f32>(&e.nbt, STORED).unwrap_or(0.0);
            machine::put(&mut e.nbt, STORED, &(stored + taken));
        });
        units - taken
    }
}

impl MjReceiver for Charged {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let [wanted, max] = self.wants(host).unwrap_or_default();
        MjStore {
            stored: f64::from((max - wanted) / PER_MJ),
            capacity: f64::from(max / PER_MJ),
            min_in: 1.0,
            max_in: f64::from(max / PER_MJ),
        }
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        self.add(host, mj as f32 * PER_MJ);
    }
}

impl EuTile for Charged {
    fn takes(&self, host: &mut dyn ServerHost) -> bool {
        self.wants(host).is_some()
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        (self.wants(host).unwrap_or_default()[0] / PER_EU) as i32
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        (self.add(host, packet as f32 * PER_EU) / PER_EU) as i32
    }
}

fn is_charged(host: &mut dyn ServerHost, at: &BlockSide) -> bool {
    let id = Game::at(host, at.level).native_block(at.pos);
    matches!(name_of(&id), Some("controller" | "chest"))
}

pub fn register(r: &mut dyn Registrar, kind: &BlockEntityTypeKey) {
    r.block_entity_capability(&MJ, kind, |host, at| {
        is_charged(host, &at).then(|| Box::new(Charged(at)) as Box<dyn MjReceiver>)
    });
    r.block_entity_capability(&EU, kind, |host, at| {
        is_charged(host, &at).then(|| Box::new(Charged(at)) as Box<dyn EuTile>)
    });
}
