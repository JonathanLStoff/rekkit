use rekkit_core::eu::{electric_item, recipes, Buffer};
use rekkit_core::inventory::ItemStack;

use crate::supplement::special;
use crate::Machine;

pub const MAX_PROGRESS: i32 = 4000;

const MAX_SPEED: i32 = 7500;

const EU_PER_TICK: i32 = 3;
const SPIN_DOWN: i32 = 4;
const MAX_IN: i32 = 32;
const STORAGE: i32 = 5000;
const MAX_OVERCLOCKERS: u32 = 32;
const MAX_TRANSFORMERS: u32 = 10;
const BATTERY_EU: i32 = 1000;

const TIN_DUST: &str = "inrustrialcraft_2:tin_dust";

pub trait World {
    fn tagged(&self, item: &str, tag: &str) -> bool;

    fn max_stack(&self, item: &str) -> Option<u32>;

    fn remainder(&self, item: &ItemStack) -> Option<ItemStack>;

    fn charge(&self, item: &ItemStack) -> i32;
    fn set_charge(&self, item: &mut ItemStack, charge: i32);

    fn powered(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    pub top_speed: i32,

    pub acceleration: i32,

    pub ramp_eu: i32,
    pub max_in: i32,
    pub capacity: i32,

    pub tier: i32,
}

impl Rates {
    pub fn of(machine: Machine, slots: &[Option<ItemStack>]) -> Self {
        let upgrades = slots.get(machine.upgrades()).unwrap_or_default();
        let count = |id: &str| -> u32 {
            let of_kind = upgrades.iter().flatten().filter(|item| item.item_id == id);
            of_kind.map(|item| item.count.min(99)).sum()
        };
        let overclockers = count("inrustrialcraft_2:overclocker_upgrade").min(MAX_OVERCLOCKERS);
        let transformers = count("inrustrialcraft_2:transformer_upgrade").min(MAX_TRANSFORMERS);
        let storage = count("inrustrialcraft_2:energy_storage_upgrade") as i32;

        let ramp_eu = i64::from(EU_PER_TICK) << overclockers;
        let max_in = MAX_IN << (2 * transformers);
        Self {
            top_speed: MAX_SPEED + 500 * overclockers as i32,
            acceleration: 1.6_f64.powi(overclockers as i32) as i32,
            ramp_eu: ramp_eu.min(i64::from(i32::MAX)) as i32,
            max_in,
            capacity: STORAGE + STORAGE * storage + max_in - 1,
            tier: 1 + transformers as i32,
        }
    }

    pub fn apply(&self, buffer: &mut Buffer) {
        buffer.capacity = self.capacity;
        buffer.max_in = self.max_in;

        buffer.energy = buffer.energy.max(self.capacity - i32::MAX);
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    pub active_changed: bool,

    pub items_changed: bool,

    pub interrupted: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub speed: i32,
    pub progress: i32,

    pub supplement_left: i32,

    pub active: bool,
}

impl State {
    pub fn tick(
        &mut self,
        machine: Machine,
        buffer: &mut Buffer,
        slots: &mut [Option<ItemStack>],
        world: &dyn World,
    ) -> Done {
        let mut done = Done::default();
        if slots.len() < machine.slot_count() {
            return done;
        }
        let rates = Rates::of(machine, slots);
        rates.apply(buffer);
        let was_active = self.active;

        if buffer.energy <= buffer.capacity {
            done.items_changed = refill(machine, buffer, rates.tier, slots, world);
        }
        if self.progress >= MAX_PROGRESS {
            done.items_changed |= self.operate(machine, slots, world);
            self.progress = 0;
            self.active = false;
        }

        let can = self.fitting(machine, slots, world).is_some();
        if buffer.energy > 0 && (can || world.powered()) {
            if self.speed < rates.top_speed {
                self.speed = (self.speed + rates.acceleration).min(rates.top_speed);
                buffer.energy -= rates.ramp_eu;
            } else {
                self.speed = rates.top_speed;
                buffer.energy -= EU_PER_TICK;
            }
            self.active = true;
        } else if self.speed != 0 {
            self.speed = (self.speed - SPIN_DOWN).max(0);
            if self.speed == 0 {
                self.active = false;
                done.interrupted = true;
            }
        }

        if can {
            self.progress += self.speed / 30;
        } else {
            self.progress = 0;
        }
        done.active_changed = self.active != was_active;
        done
    }

    pub fn click_supplement(&mut self, slot: &mut Option<ItemStack>) -> bool {
        if self.supplement_left == 0 || slot.is_none() {
            return false;
        }
        take(slot, 1);
        self.supplement_left = 0;
        true
    }

    fn result(
        &mut self,
        machine: Machine,
        slots: &[Option<ItemStack>],
        world: &dyn World,
    ) -> Option<(ItemStack, u32)> {
        let find = |item: &ItemStack| {
            let tagged = |tag: &str| world.tagged(&item.item_id, tag);
            recipes::find(machine.recipes(), &item.item_id, item.count, &tagged)
        };
        let recipe = find(slots[Machine::INPUT].as_ref()?)?;
        let (mut item, mut count) = (recipe.output.as_str(), recipe.output_count);

        if let Some(supplement) = machine.supplement().and_then(|slot| slots[slot].as_ref()) {
            let gives_tin = find(supplement).is_some_and(|recipe| recipe.output == TIN_DUST);
            match special(item, count, &supplement.item_id, gives_tin) {
                Some(special) => {
                    if self.supplement_left <= 0 {
                        self.supplement_left = special.operations;
                    }
                    (item, count) = (special.item, special.count);
                }

                None if self.supplement_left > 0 => return None,
                None => {}
            }
        }
        let made = ItemStack::new(item, count).with_max_stack(world.max_stack(item)?);
        Some((made, recipe.input_count))
    }

    fn fitting(
        &mut self,
        machine: Machine,
        slots: &[Option<ItemStack>],
        world: &dyn World,
    ) -> Option<(ItemStack, u32)> {
        let (made, used) = self.result(machine, slots, world)?;
        let room: u32 = slots[machine.outputs()]
            .iter()
            .map(|slot| room(slot.as_ref(), &made))
            .sum();
        (room >= made.count).then_some((made, used))
    }

    fn operate(
        &mut self,
        machine: Machine,
        slots: &mut [Option<ItemStack>],
        world: &dyn World,
    ) -> bool {
        let Some((mut made, used)) = self.fitting(machine, slots, world) else {
            return false;
        };
        for output in machine.outputs() {
            let put = made.count.min(room(slots[output].as_ref(), &made));
            if put == 0 {
                continue;
            }
            match &mut slots[output] {
                Some(there) => there.count += put,
                empty => {
                    *empty = Some(ItemStack {
                        count: put,
                        ..made.clone()
                    });
                }
            }
            made.count -= put;
            if let Some(supplement) = machine.supplement() {
                self.count_down(&mut slots[supplement]);
            }
        }

        let input = &mut slots[Machine::INPUT];
        let left = input.as_ref().and_then(|item| world.remainder(item));
        take(input, used);
        if input.is_none() {
            *input = left;
        }
        true
    }

    fn count_down(&mut self, supplement: &mut Option<ItemStack>) {
        if self.supplement_left == 1 {
            take(supplement, 1);
        }
        self.supplement_left = (self.supplement_left - 1).max(0);
    }
}

fn room(slot: Option<&ItemStack>, made: &ItemStack) -> u32 {
    match slot {
        None => made.max_stack_size,
        Some(there) if there.can_merge(made) => made.max_stack_size.saturating_sub(there.count),
        Some(_) => 0,
    }
}

fn take(slot: &mut Option<ItemStack>, count: u32) {
    if let Some(item) = slot {
        item.count = item.count.saturating_sub(count);
        if item.count == 0 {
            *slot = None;
        }
    }
}

fn refill(
    machine: Machine,
    buffer: &mut Buffer,
    tier: i32,
    slots: &mut [Option<ItemStack>],
    world: &dyn World,
) -> bool {
    let Some(slot) = machine.charge_slot().map(|slot| &mut slots[slot]) else {
        return false;
    };
    let Some(item) = slot else { return false };
    let single = match item.item_id.as_str() {
        "minecraft:redstone" => Some(buffer.capacity),
        "inrustrialcraft_2:single_use_battery" => Some(BATTERY_EU),
        _ => None,
    };
    if let Some(eu) = single {
        take(slot, 1);
        buffer.energy += eu;
        return true;
    }

    let spec = electric_item::spec(&item.item_id).filter(|spec| spec.provides && item.count == 1);
    let Some(spec) = spec else { return false };
    let held = world.charge(item);
    let gave = electric_item::discharge(spec, held, buffer.demand(), tier, false);
    if gave > 0 {
        world.set_charge(item, held - gave);
        buffer.energy += gave;
    }
    gave > 0
}
