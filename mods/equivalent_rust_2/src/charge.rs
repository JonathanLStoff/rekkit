//! Charged items: the saved charge state, the bar's damage and the per-tick step, all pure.

use serde::{Deserialize, Serialize};

use crate::klein::Star;
use crate::NAMESPACE;

/// The state saved with a charged stack every tick; the bar's damage is derived from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Charged {
    #[serde(default)]
    pub charge: u8,
    #[serde(default)]
    pub charge_goal: u8,
    #[serde(default)]
    pub charge_ticks: u8,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub active2: bool,
    #[serde(default)]
    pub fuel_remaining: i32,
    /// The EMC of the item a gem or void ring condensed last (`targetID`), which decides what it makes next.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub target: i32,
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

/// What an item's class sets: its charge levels and which flag bits it uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub max_charge: u8,
    pub can_activate: bool,
    pub can_activate2: bool,
}

impl Kind {
    /// Low bits kept for the flags (k): 2 with canActivate2, 1 with canActivate, else 0.
    fn shift(self) -> u32 {
        match (self.can_activate2, self.can_activate) {
            (true, _) => 2,
            (false, true) => 1,
            (false, false) => 0,
        }
    }

    /// The constructor's max damage: none without charge, else (10 * maxCharge + 1 + k) << k.
    pub fn max_damage(self) -> u32 {
        if self.max_charge == 0 {
            return 0;
        }
        let k = self.shift();
        (10 * u32::from(self.max_charge) + 1 + k) << k
    }
}

/// Charged items: (name, maxCharge, canActivate, canActivate2). Unlisted ids are not charged.
/// The philosopher's stone, mercurial eye, catalytic lens and loot ball do not override canActivate: default false.
const ITEMS: &[(&str, u8, bool, bool)] = &[
    ("dark_matter_pickaxe", 2, true, false),
    ("dark_matter_shovel", 2, true, false),
    ("dark_matter_axe", 2, false, false),
    ("dark_matter_sword", 2, true, false),
    ("dark_matter_hoe", 2, true, false),
    ("dark_matter_shears", 2, true, false),
    ("dark_matter_hammer", 2, true, false),
    ("red_matter_pickaxe", 3, true, false),
    ("red_matter_shovel", 3, true, false),
    ("red_matter_axe", 3, true, false),
    ("red_matter_hoe", 3, true, false),
    ("red_matter_hammer", 3, true, false),
    ("red_matter_shears", 3, true, false),
    ("red_matter_sword", 3, true, false),
    ("red_katar", 4, true, false),
    ("red_morning_star", 4, true, false),
    ("philosophers_stone", 4, false, false),
    ("mercurial_eye", 4, false, false),
    ("divining_rod", 0, false, false),
    ("divining_rod_mk2", 0, false, false),
    ("divining_rod_mk3", 0, false, false),
    ("catalytic_lens", 7, false, false),
    ("hyperkinetic_lens", 3, false, false),
    ("destruction_catalyst", 3, false, false),
    ("loot_ball", 1, false, false),
    ("evertide_amulet", 4, false, false),
    ("volcanite_amulet", 4, false, false),
    ("ring_of_ignition", 4, true, false),
    ("zero_ring", 4, true, false),
    ("watch_of_flowing_time", 4, true, false),
    ("swiftwolfs_rending_gale", 0, true, true),
    ("archangels_smite", 0, true, false),
    ("black_hole_band", 0, true, false),
    ("harvest_goddess_band", 0, true, false),
    ("gem_of_eternal_density", 0, true, false),
    ("soul_stone", 0, true, false),
    ("life_stone", 0, true, false),
    ("mind_stone", 0, true, false),
    ("body_stone", 0, true, false),
    ("ring_of_arcana", 0, true, false),
    ("void_ring", 0, true, false),
];

/// The charge kind of an item id, or None for an item that is not charged.
pub fn kind(id: &str) -> Option<Kind> {
    let name = id.strip_prefix(NAMESPACE)?.strip_prefix(':')?;
    ITEMS
        .iter()
        .find(|item| item.0 == name)
        .map(|&(_, max_charge, can_activate, can_activate2)| Kind {
            max_charge,
            can_activate,
            can_activate2,
        })
}

/// maxCharge of an item id; 0 for anything not charged.
pub fn max_charge(id: &str) -> u8 {
    kind(id).map_or(0, |k| k.max_charge)
}

/// A sound to play; the caller turns it into the game's call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    ChargeTick,
    Flash,
    Break,
    Heal,
}

/// A sound with its volume and pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    pub volume: f32,
    pub pitch: f32,
}

/// The bar's damage: the max less the stored charge and the flag bits.
pub fn damage(state: &Charged, kind: Kind) -> u32 {
    let stored = (u32::from(state.charge) * 10 + u32::from(state.charge_ticks)) << kind.shift();
    let flags = u32::from(kind.can_activate && state.active)
        + 2 * u32::from(kind.can_activate2 && state.active2);
    kind.max_damage().saturating_sub(stored + flags)
}

/// The charge tick's pitch: 0.5 + (maxDamage - damage) / maxDamage, as a float.
fn bar_pitch(state: &Charged, kind: Kind) -> f32 {
    let max = kind.max_damage();
    0.5 + (max - damage(state, kind)) as f32 / max as f32
}

/// doChargeTick: one step towards the goal, with its sound. The flag bits follow from the state.
pub fn tick(state: &mut Charged, kind: Kind) -> Option<Cue> {
    if kind.max_charge == 0 || state.charge >= state.charge_goal {
        return None;
    }
    let pitch = bar_pitch(state, kind);
    let sound = if state.charge_ticks < 10 {
        state.charge_ticks += 1;
        Sound::ChargeTick
    } else {
        state.charge_ticks = 0;
        state.charge += 1;
        Sound::Flash
    };
    Some(Cue {
        sound,
        volume: 1.0,
        pitch,
    })
}

/// doCharge: raise the goal by one, while below the max.
pub fn charge(state: &mut Charged, kind: Kind) {
    if state.charge < kind.max_charge && state.charge_goal < kind.max_charge {
        state.charge_goal += 1;
    }
}

/// doUncharge: drop one level, not below 0, and reset the ticks; the sound's pitch is the new level over max / 10.
pub fn uncharge(state: &mut Charged, kind: Kind) -> Option<Cue> {
    if kind.max_charge == 0 {
        return None;
    }
    state.charge = state.charge.saturating_sub(1);
    state.charge_goal = state.charge_goal.min(state.charge);
    state.charge_ticks = 0;
    let step = u8::try_from(kind.max_damage() / 10).unwrap_or(0);
    let steps = state.charge.checked_div(step).unwrap_or(0);
    Some(Cue {
        sound: Sound::Break,
        volume: 0.5,
        pitch: 0.5 + f32::from(steps),
    })
}

/// The cue of a flag change; `roll` is a random value in 0..1 for the pitch.
fn toggle_cue(on: bool, roll: f32) -> Cue {
    Cue {
        sound: if on { Sound::Heal } else { Sound::Break },
        volume: 0.8,
        pitch: 1.0 / (roll * 0.4 + 0.8),
    }
}

/// doToggle: flip the canActivate bit (damage moves by one with it).
pub fn toggle(state: &mut Charged, kind: Kind, roll: f32) -> Option<Cue> {
    if !kind.can_activate {
        return None;
    }
    state.active = !state.active;
    Some(toggle_cue(state.active, roll))
}

/// doToggle2: flip the canActivate2 bit (damage moves by two with it).
pub fn toggle2(state: &mut Charged, kind: Kind, roll: f32) -> Option<Cue> {
    if !kind.can_activate2 {
        return None;
    }
    state.active2 = !state.active2;
    Some(toggle_cue(state.active2, roll))
}

/// One inventory slot as the fuel search sees it.
#[derive(Clone, Copy, Debug)]
pub struct Slot<'a> {
    pub id: &'a str,
    pub count: u32,
    pub klein_points: i32,
}

/// What a fuel takes from its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    /// One item.
    Item,
    /// Points from a Klein star.
    KleinPoints(i32),
}

/// The slot to take from, what to take, and the fuel ticks it buys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reagent {
    pub slot: usize,
    pub take: Take,
    pub ticks: i32,
}

/// Klein points one fuel costs, and the ticks it buys.
const KLEIN_POINTS: i32 = 32;
const KLEIN_TICKS: i32 = 4;

/// Item fuels in the original's order, with the ticks one item buys.
const FUELS: [(&str, i32); 9] = [
    ("equivalent_rust_2:aeternalis_fuel", 1024),
    ("equivalent_rust_2:mobius_fuel", 256),
    ("minecraft:glowstone", 192),
    ("equivalent_rust_2:alchemical_coal", 64),
    ("minecraft:glowstone_dust", 48),
    ("minecraft:gunpowder", 24),
    ("minecraft:coal", 16),
    ("minecraft:redstone", 8),
    ("minecraft:charcoal", 4),
];

/// ConsumeReagent: the first Klein star with 32 points, else the first matching fuel item, in order.
pub fn consume_reagent(slots: &[Slot<'_>]) -> Option<Reagent> {
    let klein = slots
        .iter()
        .position(|slot| Star::from_id(slot.id).is_some() && slot.klein_points >= KLEIN_POINTS);
    if let Some(slot) = klein {
        return Some(Reagent {
            slot,
            take: Take::KleinPoints(KLEIN_POINTS),
            ticks: KLEIN_TICKS,
        });
    }
    FUELS.iter().find_map(|&(id, ticks)| {
        let slot = slots
            .iter()
            .position(|slot| slot.id == id && slot.count >= 1)?;
        Some(Reagent {
            slot,
            take: Take::Item,
            ticks,
        })
    })
}

/// The fuel of an EntityHyperkinesis shot: Klein points, or the items of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperFuel {
    /// Points from the first star that has them.
    KleinPoints { slot: usize, points: i32 },
    /// `count` items of `id`, from any slots.
    Items { id: &'static str, count: u32 },
}

/// The items of one shot's fuel per unit of cost, in the original's order.
const HYPER_FUELS: [(&str, u32); 5] = [
    ("minecraft:glowstone_dust", 1),
    ("minecraft:gunpowder", 2),
    ("minecraft:coal", 3),
    ("minecraft:redstone", 6),
    ("minecraft:charcoal", 12),
];

/// EntityHyperkinesis.ConsumeReagent: 384 Klein points per cost from a star, else `cost` times the items
/// of the first kind the player holds that many of. None, with nothing taken, when there is no fuel.
pub fn hyperkinesis_fuel(slots: &[Slot<'_>], cost: u8) -> Option<HyperFuel> {
    let points = 384 * i32::from(cost);
    let klein = slots
        .iter()
        .position(|slot| Star::from_id(slot.id).is_some() && slot.klein_points >= points);
    if let Some(slot) = klein {
        return Some(HyperFuel::KleinPoints { slot, points });
    }
    let cost = u32::from(cost);
    HYPER_FUELS.iter().find_map(|&(id, per)| {
        let count = per * cost;
        let held: u32 = slots
            .iter()
            .filter(|slot| slot.id == id)
            .map(|slot| slot.count)
            .sum();
        (held >= count).then_some(HyperFuel::Items { id, count })
    })
}
