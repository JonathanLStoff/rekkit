//! The alchemical chest's rules: what its contents switch on and the repair timer and mend. Pure.
//! The interdiction pushes mobs from the placed torch, not from the chest, so it is not here.

use serde::{Deserialize, Serialize};

use crate::condenser;
use crate::item::{insert, take_one, Item, Slots};

/// Every slot the chest keeps; the screen shows the first `SHOWN` of them.
pub const SLOTS: usize = 113;
pub const SHOWN: usize = 104;

const REPAIR_CHARM: &str = "equivalent_rust_2:talisman_of_repair";
const INTERDICTION_TORCH: &str = "equivalent_rust_2:interdiction_torch";

/// The chest's saved state; everything else is read from its slots each tick.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chest {
    /// Ticks since the last repair pass (the original's `repairTimer`).
    #[serde(default)]
    pub repair_timer: i32,
}

/// What the contents switch on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub repair: bool,
    pub attraction: bool,
    pub interdiction: bool,
}

/// `TileAlchChest#j`: a talisman of repair, an attraction ring, or an interdiction torch at damage 0.
pub fn flags<'a>(items: impl Iterator<Item = (&'a str, u32)>) -> Flags {
    items.fold(Flags::default(), |mut flags, (id, damage)| {
        match id {
            REPAIR_CHARM => flags.repair = true,
            INTERDICTION_TORCH if damage == 0 => flags.interdiction = true,
            _ if condenser::is_attraction(id) => flags.attraction = true,
            _ => {}
        }
        flags
    })
}

/// `doRepair`'s timer: a pass is due once the timer has reached 20; the timer resets and then counts
/// this tick too, so one pass every 20 ticks.
pub fn repair_due(timer: &mut i32) -> bool {
    let due = *timer >= 20;
    if due {
        *timer = 0;
    }
    *timer += 1;
    due
}

/// `doRepair` on one stack: a damaged, uncharged, damageable item gets one point back.
pub fn mends(damage: u32, max_damage: u32, charged: bool) -> bool {
    !charged && max_damage > 0 && damage >= 1
}

/// The chest takes an item into any of its slots; returns what does not fit.
pub fn add(slots: &mut Slots, item: Item) -> Option<Item> {
    insert(slots, 0..SLOTS, item)
}

/// What a gem of eternal density or a void ring makes in a container, dearest first.
const PRODUCTS: [&str; 5] = [
    "equivalent_rust_2:red_matter",
    "equivalent_rust_2:dark_matter",
    "minecraft:diamond",
    "minecraft:gold_ingot",
    "minecraft:iron_ingot",
];
/// How many items one tick takes in.
const BITES: usize = 10;

/// `doCondense` and `AnalyzeTier` of the chest, the bag and the condenser: the dearest product that the
/// `stored` EMC and the cheaper items in `slots[from..]` pay for. Up to ten of those items go into the
/// store, then one product comes out of it. `valid` is the engine's block check.
pub fn condense(
    slots: &mut Slots,
    from: usize,
    stored: &mut i32,
    valid: &dyn Fn(&Item) -> bool,
) -> bool {
    let end = slots.len();
    let worth = |slot: &Option<Item>| {
        let item = slot.as_ref()?;
        let known = condenser::valid_material(item, valid);
        known.then(|| (item.emc(), item.stack.count))
    };
    let input = slots.get(from..).unwrap_or_default();
    let least = input.iter().filter_map(worth).map(|(emc, _)| emc).min();
    for id in PRODUCTS {
        let price = crate::emc::value(id);
        if least.unwrap_or(0) >= price {
            return false;
        }
        let cheaper = slots.get(from..).unwrap_or_default().iter();
        let cheaper = cheaper.filter_map(worth).filter(|(emc, _)| *emc < price);
        let tier: i64 = cheaper.map(|(e, n)| i64::from(e) * i64::from(n)).sum();
        if tier + i64::from(*stored) < i64::from(price) {
            continue;
        }
        for _ in 0..BITES {
            if tier + i64::from(*stored) < i64::from(price) {
                break;
            }
            let next = (from..end).find_map(|at| {
                let (emc, _) = worth(&slots[at])?;
                (emc < price).then_some((at, emc))
            });
            let Some((at, emc)) = next else {
                break;
            };
            take_one(&mut slots[at]);
            *stored = stored.saturating_add(emc);
        }
        let mut made = Item::new(id, 1);
        made.stack.max_stack_size = 64;
        let fits = |slot: &Option<Item>| match slot {
            None => true,
            Some(there) => there.same(&made) && there.room() > 0,
        };
        if *stored >= price && slots[from..].iter().any(fits) {
            insert(slots, from..end, made);
            *stored -= price;
        }
        return true;
    }
    false
}
