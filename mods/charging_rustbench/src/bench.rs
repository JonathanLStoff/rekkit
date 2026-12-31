use std::ops::Range;

use rekkit_core::eu::{electric_item, Buffer};

use crate::Bench;

pub const SLOTS: usize = 17;
pub const WORK: Range<usize> = 0..12;
pub const SOURCE: usize = 12;
pub const UPGRADES: Range<usize> = 13..17;

pub const OVERCLOCKER: &str = "inrustrialcraft_2:overclocker_upgrade";
pub const TRANSFORMER: &str = "inrustrialcraft_2:transformer_upgrade";
pub const STORAGE: &str = "inrustrialcraft_2:energy_storage_upgrade";
pub const DUST: &str = "minecraft:redstone";
pub const SINGLE_USE_BATTERY: &str = "inrustrialcraft_2:single_use_battery";

pub const BOLT_HEIGHT: i32 = 14;

const MAX_OVERCLOCKERS: u32 = 16;
const MAX_TRANSFORMERS: u32 = 10;
const STORAGE_EU: i32 = 10_000;
const SINGLE_USE_EU: i32 = 1_000;

pub trait World {
    fn count(&self, slot: usize) -> u32;

    fn is(&self, slot: usize, id: &str) -> bool;

    fn electric(&self, slot: usize) -> bool;

    fn charge(&mut self, slot: usize, energy: i32, tier: i32) -> i32;

    fn discharge(&mut self, slot: usize, room: i32, tier: i32) -> i32;

    fn split_one(&mut self, from: usize, to: usize);

    fn use_one(&mut self, slot: usize);
}

const fn voltage(tier: i32) -> i32 {
    1 << (2 * tier + 3)
}

impl Bench {
    pub const fn tier(self) -> i32 {
        match self {
            Self::Mk1 => 1,
            Self::Mk2 => 2,
            Self::Mk3 => 3,
        }
    }

    pub const fn packet(self) -> i32 {
        voltage(self.tier())
    }

    pub const fn base_capacity(self) -> i32 {
        4 * self.packet()
    }

    pub const fn demand(self, buffer: &Buffer, powered: bool) -> i32 {
        if powered || buffer.energy > buffer.capacity - self.packet() {
            0
        } else {
            buffer.demand()
        }
    }

    pub fn bolt(self, energy: i32, capacity: i32) -> i32 {
        let full = i64::from(capacity.saturating_sub(self.packet())).max(1);
        let lit = i64::from(energy) * i64::from(BOLT_HEIGHT) / full;
        lit.clamp(0, i64::from(BOLT_HEIGHT)) as i32
    }

    pub fn tick(self, buffer: &mut Buffer, powered: bool, world: &mut dyn World) -> Done {
        let rates = Rates::read(self, world);
        rates.apply(buffer);
        let mut done = Done::default();

        self.use_source(buffer, rates, world, &mut done);
        if powered {
            for slot in WORK {
                drain(slot, buffer, rates, world, &mut done);
            }
            done.packet = buffer.energy.min(self.packet());
        } else {
            for slot in WORK {
                if buffer.energy <= 0 {
                    break;
                }
                charge(slot, buffer, rates, world, &mut done);
            }
        }
        done
    }

    fn use_source(self, buffer: &mut Buffer, rates: Rates, world: &mut dyn World, done: &mut Done) {
        let room = buffer.demand();
        if room <= 0 || world.count(SOURCE) == 0 {
            return;
        }
        let gave = if world.is(SOURCE, DUST) {
            world.use_one(SOURCE);
            self.base_capacity()
        } else if world.is(SOURCE, SINGLE_USE_BATTERY) {
            world.use_one(SOURCE);
            SINGLE_USE_EU
        } else if world.count(SOURCE) == 1 {
            world.discharge(SOURCE, room, rates.tier).clamp(0, room)
        } else {
            0
        };
        buffer.energy += gave;
        done.moved(SOURCE, -gave);
    }
}

fn drain(slot: usize, buffer: &mut Buffer, rates: Rates, world: &mut dyn World, done: &mut Done) {
    if world.count(slot) != 1 {
        return;
    }
    for _ in 0..rates.operations {
        let room = buffer.demand().min(rates.max_in);
        if room <= 0 {
            return;
        }
        let gave = world.discharge(slot, room, rates.tier).clamp(0, room);
        if gave == 0 {
            return;
        }
        buffer.energy += gave;
        done.moved(slot, -gave);
    }
}

fn charge(slot: usize, buffer: &mut Buffer, rates: Rates, world: &mut dyn World, done: &mut Done) {
    if !world.electric(slot) {
        return;
    }
    if world.count(slot) > 1 {
        if let Some(empty) = WORK.into_iter().find(|&to| world.count(to) == 0) {
            world.split_one(slot, empty);
            done.items_changed = true;
        }
    }
    if world.count(slot) != 1 {
        return;
    }
    for _ in 0..rates.operations {
        if buffer.energy <= 0 {
            return;
        }
        let took = world
            .charge(slot, buffer.energy, rates.tier)
            .clamp(0, buffer.energy);
        if took == 0 {
            return;
        }
        buffer.energy -= took;
        done.moved(slot, took);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    pub operations: u32,
    pub tier: i32,
    pub max_in: i32,
    pub capacity: i32,
}

impl Rates {
    pub fn new(bench: Bench, overclockers: u32, transformers: u32, storage: u32) -> Self {
        let overclockers = overclockers.min(MAX_OVERCLOCKERS) as i32;
        let tier = bench.tier() + transformers.min(MAX_TRANSFORMERS) as i32;
        let storage = i32::try_from(storage).unwrap_or(i32::MAX);
        Self {
            operations: 0.7_f64.powi(-overclockers).round() as u32,
            tier,
            max_in: voltage(tier),
            capacity: bench
                .base_capacity()
                .saturating_add(STORAGE_EU.saturating_mul(storage)),
        }
    }

    pub fn read(bench: Bench, world: &dyn World) -> Self {
        let count = |id: &str| -> u32 {
            UPGRADES
                .filter(|&slot| world.is(slot, id))
                .map(|slot| world.count(slot))
                .sum()
        };
        Self::new(
            bench,
            count(OVERCLOCKER),
            count(TRANSFORMER),
            count(STORAGE),
        )
    }

    pub fn apply(&self, buffer: &mut Buffer) {
        buffer.capacity = self.capacity;
        buffer.max_in = self.max_in;
        buffer.over = 0;
        buffer.energy = buffer.energy.max(0);
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    pub packet: i32,

    pub into_items: [i32; SLOTS],

    pub items_changed: bool,
}

impl Done {
    fn moved(&mut self, slot: usize, energy: i32) {
        self.into_items[slot] += energy;
        self.items_changed |= energy != 0;
    }
}

pub fn is_upgrade(id: &str) -> bool {
    [OVERCLOCKER, TRANSFORMER, STORAGE].contains(&id)
}

pub fn accepts(slot: usize, id: &str) -> bool {
    if WORK.contains(&slot) {
        return true;
    }
    if slot == SOURCE {
        return id == DUST
            || id == SINGLE_USE_BATTERY
            || electric_item::spec(id).is_some_and(|spec| spec.provides);
    }
    UPGRADES.contains(&slot) && is_upgrade(id)
}

pub fn pipes_take(slot: usize) -> bool {
    WORK.contains(&slot) || slot == SOURCE
}

pub fn shift_click_slots(id: &str) -> Range<usize> {
    if is_upgrade(id) {
        UPGRADES
    } else {
        WORK
    }
}
