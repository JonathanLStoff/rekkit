//! Energy collectors (`TileCollector`, mk1 to mk3): sun time buys klein points and fuel upgrades, the surplus goes to power neighbours.

use std::ops::{Range, RangeInclusive};

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::emc;
use crate::item::{insert, take_one, Item, Slots};
use crate::klein::Star;
use crate::pace::{
    klein_bar, reciprocal, set_slot, sides_where, slot, slot_mut, take_copy, take_slot, World,
    ENERGY_SIDES,
};

/// Sun time that buys one klein point or one fuel level.
const UNIT: i32 = 80;
/// The buffer's most sun time (the time bar's full scale).
const BUFFER: i32 = 800_000;
/// Stack limit of a slot (`d()`), and the fill limit of a merge.
const STACK_LIMIT: u32 = 64;
const SUN_BAR: i32 = 12;
const FUEL_BAR: i32 = 24;
const TIME_BAR: i32 = 48;
const AETERNALIS: &str = "equivalent_rust_2:aeternalis_fuel";
const MOBIUS: &str = "equivalent_rust_2:mobius_fuel";
const DARK_MATTER: &str = "equivalent_rust_2:dark_matter";

/// The three collector tiers: slot layout and production per light level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Mk1,
    Mk2,
    Mk3,
}

impl Tier {
    pub fn from_name(name: &str) -> Option<Tier> {
        Some(match name {
            "energy_collector_mk1" => Tier::Mk1,
            "energy_collector_mk2" => Tier::Mk2,
            "energy_collector_mk3" => Tier::Mk3,
            _ => return None,
        })
    }

    /// Slot count: working slot 0, inputs, output, lock.
    pub fn slots(self) -> usize {
        match self {
            Tier::Mk1 => 11,
            Tier::Mk2 => 15,
            Tier::Mk3 => 19,
        }
    }

    /// Production per light level (`getProduction`).
    fn multiplier(self) -> i32 {
        match self {
            Tier::Mk1 => 1,
            Tier::Mk2 => 3,
            Tier::Mk3 => 10,
        }
    }

    pub fn lock(self) -> usize {
        self.slots() - 1
    }

    pub fn output(self) -> usize {
        self.slots() - 2
    }

    fn last_input(self) -> usize {
        self.slots() - 3
    }

    pub fn inputs(self) -> RangeInclusive<usize> {
        1..=self.last_input()
    }

    /// What a side exposes: the bottom reaches slot 0 only, the other sides the inputs and output.
    pub fn side_slots(self, side: Direction) -> Range<usize> {
        if side == Direction::Down {
            0..1
        } else {
            1..self.output() + 1
        }
    }
}

/// What a collector saves, plus `using_power`, which a neighbour's receive reads between ticks.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct Collector {
    #[serde(default)]
    pub sun_time: i32,
    #[serde(default)]
    pub accumulate: i32,
    #[serde(default)]
    pub sun_status: i32,
    #[serde(default)]
    pub time_factor: f32,
    #[serde(default)]
    pub using_power: bool,
}

/// Every scaled value the collector screen draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gauges {
    /// Sun bar, 0..=12.
    pub sun: i32,
    /// Fuel progress, 0..=24.
    pub fuel: i32,
    /// Time bar, 0..=48.
    pub time: i32,
    /// Klein bar, 0..=48.
    pub klein: i32,
    /// Sun time in klein points, shown at the time bar.
    pub time_points: i32,
    /// Klein points, shown only while the collector uses power.
    pub klein_points: Option<i32>,
}

impl Collector {
    /// One server tick; true when something visible changed.
    pub fn tick(
        &mut self,
        tier: Tier,
        slots: &mut Slots,
        light: i32,
        factor: f32,
        world: &mut dyn World,
    ) -> bool {
        if slots.len() < tier.slots() {
            return false;
        }
        self.sun_time = self.sun_time.max(0);
        self.sun_status = light * SUN_BAR / 16;
        self.time_factor = factor;
        let using = can_upgrade(tier, slots) && can_collect(tier, slots, world);
        self.using_power = using;
        shift(tier, slots);
        let amount = factored(tier, light, factor);
        if using {
            self.work(tier, slots, amount, world)
        } else {
            self.sun_time += self.accumulate;
            self.accumulate = 0;
            self.send_all(amount, world)
        }
    }

    /// The tick while using power: sun time becomes klein points, or fuel upgrades.
    fn work(&mut self, tier: Tier, slots: &mut Slots, amount: i32, world: &mut dyn World) -> bool {
        let mut changed = false;
        self.sun_time += amount;
        if self.accumulate > 0 {
            self.sun_time += self.accumulate;
            self.accumulate = 0;
        }
        if let Some(level) = slot(slots, 0).and_then(Item::star).map(Star::level) {
            let mut cycles = amount * i32::from(level);
            while cycles > 0
                && self.sun_time >= UNIT
                && slot_mut(slots, 0).is_some_and(|star| star.charge(1))
            {
                self.sun_time -= UNIT;
                cycles -= 1;
                changed = true;
            }
        } else {
            loop {
                let gap = fuel_gap(tier, slots, world);
                if gap <= 0 || self.sun_time < gap * UNIT || !uptier(tier, slots, world) {
                    break;
                }
                self.sun_time -= gap * UNIT;
                changed = true;
            }
        }
        changed
    }

    /// `sendAllPackets`: shares `amount` over the neighbours that take it, or buffers it.
    fn send_all(&mut self, amount: i32, world: &mut dyn World) -> bool {
        let split = sides_where(|side| offer(world, side, amount));
        if split == 0 {
            if self.sun_time <= BUFFER - amount {
                self.sun_time += amount;
                return true;
            }
            return false;
        }
        let drain = amount / split;
        if drain < 1 {
            return false;
        }
        let mut changed = false;
        for side in ENERGY_SIDES {
            changed |= push(world, side, drain);
        }
        changed
    }

    /// `receiveEnergy`: accepted only while the collector uses power; the amount goes to the time buffer.
    pub fn receive(&mut self, amount: i32, simulate: bool) -> bool {
        if !self.using_power {
            return false;
        }
        if !simulate {
            self.accumulate += amount;
        }
        true
    }

    /// The values the screen draws, from the saved state and the slots (no changes).
    pub fn gauges(&self, tier: Tier, slots: &Slots) -> Gauges {
        let working = slot(slots, 0);
        let klein_points = if self.using_power {
            working.and_then(|held| held.star().map(|_| held.points))
        } else {
            None
        };
        Gauges {
            sun: self.sun_status,
            fuel: self.fuel_progress(tier, slots),
            time: self.sun_time.saturating_mul(TIME_BAR) / BUFFER,
            klein: klein_bar(working, TIME_BAR),
            time_points: self.sun_time / UNIT,
            klein_points,
        }
    }

    /// `getSunProgressScaled(24)`; the canUpgrade-false case reads as an empty slot (see report).
    fn fuel_progress(&self, tier: Tier, slots: &Slots) -> i32 {
        let Some(working) = slot(slots, 0) else {
            return 0;
        };
        let gap = next_of(slots, tier.lock(), working).map_or(0, |next| next.emc() - working.emc());
        if gap <= 0 {
            return if working.star().is_some() {
                FUEL_BAR
            } else {
                0
            };
        }
        (self.sun_time.saturating_mul(FUEL_BAR) / gap.saturating_mul(UNIT)).clamp(0, FUEL_BAR)
    }
}

/// Energy per tick: light times the tier multiplier, times the time factor's reciprocal, truncated.
fn factored(tier: Tier, light: i32, factor: f32) -> i32 {
    ((light * tier.multiplier()) as f32 * reciprocal(factor)) as i32
}

/// `receiveEnergy` probe: a neighbour gets the amount plus its own relayBonus.
fn offer(world: &mut dyn World, side: Direction, amount: i32) -> bool {
    let bonus = world.neighbour_bonus(side);
    world.accepts(side, amount + bonus)
}

/// `sendEnergy`: the amount plus the neighbour's relayBonus.
fn push(world: &mut dyn World, side: Direction, amount: i32) -> bool {
    let bonus = world.neighbour_bonus(side);
    world.send(side, amount + bonus)
}

/// Pipes: fuel goes into the inputs, a klein star into slot 0 only when it is empty; anything else is refused.
/// Returns what was not taken.
pub fn insert_from(tier: Tier, slots: &mut Slots, item: Item, simulate: bool) -> Option<Item> {
    if simulate {
        let mut scratch = slots.to_vec();
        return accept(tier, &mut scratch, item);
    }
    accept(tier, slots, item)
}

fn accept(tier: Tier, slots: &mut Slots, item: Item) -> Option<Item> {
    if emc::is_fuel(item.id()) {
        return insert(slots, 0..tier.last_input() + 1, item);
    }
    if item.star().is_some() && slot(slots, 0).is_none() {
        set_slot(slots, 0, Some(item));
        return None;
    }
    Some(item)
}

/// Pipes: a klein star from slot 0, else one aeternalis or lock-matching item from the output range.
pub fn extract_from(tier: Tier, slots: &mut Slots, simulate: bool) -> Option<Item> {
    if slot(slots, 0).is_some_and(|held| held.star().is_some()) {
        return take_copy(slots, 0, simulate);
    }
    let lock = slot(slots, tier.lock()).cloned();
    let index = (1..=tier.output()).find(|&i| {
        slot(slots, i).is_some_and(|held| {
            held.id() == AETERNALIS || lock.as_ref().is_some_and(|l| l.same(held))
        })
    })?;
    if simulate {
        slot(slots, index).map(|held| held.with_count(1))
    } else {
        slots.get_mut(index).and_then(take_one)
    }
}

/// The lock accepts its own item; with no lock any item fits.
fn matches_lock(lock: Option<&Item>, held: &Item) -> bool {
    match lock {
        None => true,
        Some(l) => l.same(held),
    }
}

fn fuel_not_aeternalis(held: &Item) -> bool {
    emc::is_fuel(held.id()) && held.id() != AETERNALIS
}

/// `canUpgrade`: pulls fuel into slot 0 when it is empty, and says whether slot 0 can be upgraded.
fn can_upgrade(tier: Tier, slots: &mut Slots) -> bool {
    let (lock, output) = (tier.lock(), tier.output());
    if slot(slots, 0).is_none() {
        let lock_item = slot(slots, lock).cloned();
        let pulled = tier.inputs().rev().find(|&i| {
            slot(slots, i).is_some_and(|held| {
                !lock_item.as_ref().is_some_and(|l| l.same(held)) && fuel_not_aeternalis(held)
            })
        });
        if let Some(i) = pulled {
            let moved = take_slot(slots, i);
            set_slot(slots, 0, moved);
        }
    }
    if slot(slots, 0).is_none() {
        if slot(slots, output).is_none() {
            return false;
        }
        if slot(slots, output).is_some_and(fuel_not_aeternalis) {
            let moved = take_slot(slots, output);
            set_slot(slots, 0, moved);
        }
    }
    let Some(working) = slot(slots, 0).cloned() else {
        return false;
    };
    if working.star().is_some() {
        if working
            .star()
            .is_some_and(|star| star.add(working.points, 1).is_some())
        {
            return true;
        }
        if slot(slots, output).is_none() {
            let star = take_slot(slots, 0);
            set_slot(slots, output, star);
            return false;
        }
        for i in tier.inputs() {
            if slot(slots, i).is_none() {
                let out = take_slot(slots, output);
                set_slot(slots, i, out);
                let star = take_slot(slots, 0);
                set_slot(slots, output, star);
                return false;
            }
        }
        return false;
    }
    let id = working.id();
    (id != AETERNALIS && emc::is_fuel(id)) || id == DARK_MATTER
}

/// `canCollect`: fills slot 0 from the inputs, makes room in the output, and says whether an upgrade fits.
fn can_collect(tier: Tier, slots: &mut Slots, world: &mut dyn World) -> bool {
    let (lock, output) = (tier.lock(), tier.output());
    if slot(slots, 0).is_none() {
        let lock_item = slot(slots, lock).cloned();
        let taken = tier
            .inputs()
            .find(|&i| slot(slots, i).is_some_and(|held| matches_lock(lock_item.as_ref(), held)));
        if let Some(i) = taken {
            let moved = take_slot(slots, i);
            set_slot(slots, 0, moved);
        }
        if slot(slots, 0).is_none() {
            return false;
        }
    }
    let Some(working) = slot(slots, 0).cloned() else {
        return false;
    };
    if working.star().is_some() {
        return true;
    }
    let Some(next) = next_fuel(slots, lock, &working, world) else {
        return false;
    };
    let Some(out) = slot(slots, output).cloned() else {
        return true;
    };
    if !out.same(&next) {
        for i in tier.inputs() {
            if slot(slots, i).is_none() {
                let moved = take_slot(slots, output);
                set_slot(slots, i, moved);
                return true;
            }
            if slot(slots, i).is_some_and(|held| held.same(&out)) && top_up(slots, output, i) {
                return true;
            }
        }
    }
    let Some(out) = slot(slots, output).cloned() else {
        return true;
    };
    if !out.same(&next) {
        return false;
    }
    if out.stack.count < STACK_LIMIT && out.stack.count < out.stack.max_stack_size {
        return true;
    }
    for x in 1..=output {
        let Some(held) = slot(slots, x).cloned() else {
            continue;
        };
        let wanted = held.id() == MOBIUS || slot(slots, lock).is_some_and(|l| l.same(&held));
        let full = held.stack.count >= held.stack.max_stack_size;
        if wanted && full && world.to_chest(held) {
            set_slot(slots, x, None);
        }
    }
    let Some(out) = slot(slots, output).cloned() else {
        return true;
    };
    for i in tier.inputs() {
        if slot(slots, i).is_none() {
            let moved = take_slot(slots, output);
            set_slot(slots, i, moved);
            return true;
        }
        if slot(slots, i).is_some_and(|held| held.same(&out)) && top_up(slots, output, i) {
            return true;
        }
    }
    match slot(slots, output) {
        Some(held) => held.stack.count < next.stack.max_stack_size,
        None => true,
    }
}

/// Moves one at a time from `from` into `to` while `to` is under the limit; true when `from` empties.
fn top_up(slots: &mut Slots, from: usize, to: usize) -> bool {
    while slot(slots, from).is_some()
        && slot(slots, to).is_some_and(|held| held.stack.count < STACK_LIMIT)
    {
        slots.get_mut(from).and_then(take_one);
        if let Some(held) = slot_mut(slots, to) {
            held.stack.count += 1;
        }
        if slot(slots, from).is_none() {
            return true;
        }
    }
    false
}

/// `getNextFuel`: the chain's next item when the lock is empty, else the lock item when it is worth more.
/// A lock that is not fuel is dropped into the world.
fn next_fuel(slots: &mut Slots, lock: usize, item: &Item, world: &mut dyn World) -> Option<Item> {
    if slot(slots, lock).is_some_and(|target| !emc::is_fuel(target.id())) {
        if let Some(dropped) = take_slot(slots, lock) {
            world.drop(dropped);
        }
        return None;
    }
    next_of(slots, lock, item)
}

/// `getNextFuel` without side effects.
fn next_of(slots: &Slots, lock: usize, item: &Item) -> Option<Item> {
    match slot(slots, lock) {
        None => emc::next_fuel(item.id()).map(|id| Item::new(id, 1)),
        Some(target) => {
            (emc::is_fuel(target.id()) && item.emc() < target.emc()).then(|| target.with_count(1))
        }
    }
}

/// `getFuelDifference`: EMC gained by the next upgrade of slot 0, 0 when there is none.
fn fuel_gap(tier: Tier, slots: &mut Slots, world: &mut dyn World) -> i32 {
    let Some(working) = slot(slots, 0).cloned() else {
        return 0;
    };
    next_fuel(slots, tier.lock(), &working, world).map_or(0, |next| next.emc() - working.emc())
}

/// `uptierFuel`: one item of slot 0 becomes its next fuel in the output; false when there is no next fuel.
fn uptier(tier: Tier, slots: &mut Slots, world: &mut dyn World) -> bool {
    let Some(working) = slot(slots, 0).cloned() else {
        return false;
    };
    let Some(next) = next_fuel(slots, tier.lock(), &working, world) else {
        return false;
    };
    slots.get_mut(0).and_then(take_one);
    if next.id() == AETERNALIS && world.to_chest(next.clone()) {
        return true;
    }
    if let Some(left) = insert(slots, tier.output()..tier.output() + 1, next) {
        world.drop(left);
    }
    true
}

/// Moves each stack one slot down the inputs when the slot below is empty (the last input first).
fn shift(tier: Tier, slots: &mut Slots) {
    for s in (2..=tier.last_input()).rev() {
        let (head, tail) = slots.split_at_mut(s);
        if let (Some(prev), Some(cur)) = (head.last_mut(), tail.first_mut()) {
            if cur.is_none() {
                *cur = prev.take();
            }
        }
    }
}
