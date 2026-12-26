//! Energy condenser: the stored EMC, the target and its output, absorbing input stacks and the pull of nearby items. Pure.

use serde::{Deserialize, Serialize};

use crate::item::{insert, take_one, Item, Slots};
use rekkit_core::inventory::ItemStack;

/// Slot 0 is the target; slots 1..SLOTS are the 13 x 7 input grid.
pub const SLOTS: usize = 92;
/// The gauge's width in pixels.
pub const GAUGE: i32 = 102;
/// Stored EMC is kept in 1/80 units, capped at 10,000,000 EMC.
const UNIT: i64 = 80;
const CAP: i64 = 800_000_000;

const RED_MATTER: &str = "equivalent_rust_2:red_matter";
const VOID_RING: &str = "equivalent_rust_2:void_ring";
const ETERNAL_DENSITY: &str = "equivalent_rust_2:gem_of_eternal_density";
const BLACK_HOLE_BAND: &str = "equivalent_rust_2:black_hole_band";

/// Half-size of the pull box around the condenser, and the box the grab test uses (offsets from the block).
pub const PULL_RADIUS: f64 = 10.0;
pub const GRAB_MIN: f64 = -0.5;
pub const GRAB_MAX: f64 = 1.25;

/// The condenser's saved state; everything else is read from the slots each tick.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Condenser {
    /// Stored EMC in 1/80 units (the original's `scaledEnergy`).
    #[serde(default)]
    pub scaled_energy: i64,
}

/// Whether the original's `j()` switches this item on (rings that attract or condense).
pub fn is_ring(id: &str) -> bool {
    matches!(id, VOID_RING | ETERNAL_DENSITY | BLACK_HOLE_BAND)
}

/// The motion added to a loot ball or item at `from` when pulled toward the condenser centre `to`.
/// The returned value already includes the original's 1.2 factor.
pub fn pull(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    // the original multiplies by the float 0.02F
    let speed = f64::from(0.02_f32);
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let dist_sq: f64 = d.iter().map(|v| v * v).sum();
    let quartic = dist_sq * dist_sq;
    // out of the pull range, or on the centre where the original divides by zero
    if quartic > 1296.0 || quartic == 0.0 {
        return [0.0; 3];
    }
    d.map(|v| (v * speed / quartic * 216.0).clamp(-0.1, 0.1) * 1.2)
}

fn target(slots: &Slots) -> Option<&Item> {
    slots.first()?.as_ref()
}

/// `getTargetValue`: the EMC of one target, 0 with none. The original casts the share of durability left to
/// an int, so a damaged one is worth nothing.
fn target_value(slots: &Slots) -> i64 {
    target(slots)
        .filter(|item| item.max_damage == 0 || item.stack.damage == 0)
        .map_or(0, |item| i64::from(item.emc()))
}

/// The original's `a(aan)` test: same id and damage. NBT (points, extra) is not compared.
fn same_kind(a: &Item, b: &Item) -> bool {
    a.id() == b.id() && a.stack.damage == b.stack.damage
}

/// The output stack: one item of the target's kind. Klein points and extra are not carried, so a full star or
/// a filled container does not come out again and again.
fn fresh(target: &Item) -> Item {
    let mut stack = ItemStack::new(target.id().to_string(), 1);
    stack.damage = target.stack.damage;
    stack.max_stack_size = target.stack.max_stack_size;
    stack.extra = None;
    Item {
        stack,
        max_damage: target.max_damage,
        points: 0,
    }
}

/// `roomFor`: whether one more target fits in the input grid.
fn room_for(slots: &Slots) -> bool {
    let Some(made) = target(slots).map(fresh) else {
        return false;
    };
    slots.iter().skip(1).any(|slot| match slot {
        None => true,
        Some(there) => there.same(&made) && there.room() > 0,
    })
}

/// `canCondense`: there is a target worth energy, and the grid is not full or has room for its output.
fn can_condense(slots: &Slots) -> bool {
    target_value(slots) != 0 && (!slots.iter().all(Option::is_some) || room_for(slots))
}

/// `isValidMaterial`: EMC, not a Klein star or Red Matter, and the engine's block check passes.
pub fn valid_material(item: &Item, valid: &dyn Fn(&Item) -> bool) -> bool {
    item.emc() != 0 && item.star().is_none() && item.id() != RED_MATTER && valid(item)
}

impl Condenser {
    /// `latentEnergy`: the stored EMC whole.
    pub fn latent(&self) -> i64 {
        self.scaled_energy / UNIT
    }

    /// The progress bar's width, 0 to GAUGE.
    pub fn gauge(&self, slots: &Slots) -> i32 {
        let value = target_value(slots);
        if value == 0 {
            return 0;
        }
        let stored = self.latent();
        if stored > value {
            return GAUGE;
        }
        i32::try_from(stored * i64::from(GAUGE) / value).unwrap_or(GAUGE)
    }

    /// `receiveEnergy`: takes `amount` (1/80 units) while there is a target; `simulate` only asks.
    pub fn receive(&mut self, amount: i32, simulate: bool, slots: &Slots) -> bool {
        let total = self.scaled_energy + i64::from(amount);
        if !can_condense(slots) || total > CAP {
            return false;
        }
        if !simulate {
            self.scaled_energy = total;
        }
        true
    }

    /// One tick: condense while energy covers a target, then absorb one input stack.
    /// Returns true if anything changed.
    pub fn tick(&mut self, slots: &mut Slots, valid: &dyn Fn(&Item) -> bool) -> bool {
        let before = (self.clone(), slots.to_vec());
        if can_condense(slots) {
            self.condense(slots);
            self.absorb(slots, valid);
        }
        *self != before.0 || slots.iter().ne(before.1.iter())
    }

    /// Output: while energy covers one target and there is room, push one target out.
    fn condense(&mut self, slots: &mut Slots) {
        let cost = target_value(slots) * UNIT;
        let Some(one) = target(slots).map(fresh) else {
            return;
        };
        while self.scaled_energy >= cost && room_for(slots) {
            self.scaled_energy -= cost;
            insert(slots, 1..SLOTS, one.clone());
        }
    }

    /// Absorb: the first input stack that has EMC, is not the target (id and damage) and fits the cap gives one item.
    fn absorb(&mut self, slots: &mut Slots, valid: &dyn Fn(&Item) -> bool) {
        let found = {
            let target = target(slots);
            (1..slots.len()).find_map(|index| {
                let item = slots.get(index)?.as_ref()?;
                let gain = i64::from(item.emc()) * UNIT;
                let fits = gain != 0 && self.scaled_energy + gain <= CAP;
                let other = target.is_none_or(|t| !same_kind(item, t));
                (fits && other && valid_material(item, valid)).then_some((index, gain))
            })
        };
        if let Some((index, gain)) = found {
            self.scaled_energy += gain;
            if let Some(slot) = slots.get_mut(index) {
                take_one(slot);
            }
        }
    }
}

/// `addItem`: every side feeds the input grid in slot order; returns what does not fit.
pub fn add(slots: &mut Slots, item: Item) -> Option<Item> {
    insert(slots, 1..SLOTS, item)
}

/// `extractItem`: one input item of the target's kind (any when there is none), removed when `remove`.
pub fn extract(slots: &mut Slots, remove: bool) -> Option<Item> {
    let target = target(slots).cloned();
    let at = (1..slots.len()).find(|&index| {
        matches!(slots.get(index), Some(Some(item)) if target.as_ref().is_none_or(|t| same_kind(item, t)))
    })?;
    let slot = slots.get_mut(at)?;
    if remove {
        take_one(slot)
    } else {
        slot.as_ref().map(|item| item.with_count(1))
    }
}

/// Whether the id is an attraction ring: a Void Ring or the Black Hole Band (`ItemAttractionRing`).
pub fn is_attraction(id: &str) -> bool {
    matches!(id, VOID_RING | BLACK_HOLE_BAND)
}

/// Whether an attraction ring is in the slots (`attractionOn`).
pub fn attracts(slots: &Slots) -> bool {
    slots.iter().flatten().any(|item| is_attraction(item.id()))
}
