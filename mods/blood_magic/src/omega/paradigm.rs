use super::elements::{Element, Piece};
use crate::reagent::Reagent;

pub const MAX_ENCHANTABILITY: i32 = 70;

pub const MAX_ROLL_LEVEL: i32 = 30;

pub fn element_of(reagent: Reagent) -> Option<Element> {
    match reagent {
        Reagent::Incendium => Some(Element::Fire),
        Reagent::Aquasalus => Some(Element::Water),
        Reagent::Terrae => Some(Element::Earth),
        Reagent::Aether => Some(Element::Wind),
        _ => None,
    }
}

pub fn converts(worn: [&str; 4], element: Element) -> bool {
    Piece::ALL
        .iter()
        .zip(worn)
        .all(|(&piece, id)| id == element.bound_id(piece))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnchantPlan {
    pub enchantability: i32,
    pub level: i32,
    pub rolls: i32,
}

pub fn enchant_plan(enchantability: i32, enchantment_level: i32) -> EnchantPlan {
    let level = enchantment_level.min(MAX_ROLL_LEVEL);
    EnchantPlan {
        enchantability: enchantability.min(MAX_ENCHANTABILITY),
        level,
        rolls: 1 + enchantment_level - level,
    }
}

pub fn roll_seed(
    world_seed: i64,
    stability: i32,
    affinity: i32,
    enchantability: i32,
    enchantment_level: i32,
    pos: [i32; 3],
) -> i64 {
    let [x, y, z] = pos;
    let terms = stability
        .wrapping_mul(affinity.wrapping_add(7))
        .wrapping_mul(94) as i64
        + 84_321i32.wrapping_mul(x) as i64
        - 17_423i32.wrapping_mul(y) as i64
        + 76i32.wrapping_mul(z) as i64
        - 1_623_451i32.wrapping_mul(enchantability) as i64
        + 2i32.wrapping_mul(enchantment_level) as i64;
    world_seed.wrapping_add(terms)
}

pub fn merged_level(rolled: &[u32]) -> u32 {
    let mut counts = vec![0u32; 1];
    for &level in rolled {
        let level = level as usize;
        if level >= counts.len() {
            counts.resize(level + 1, 0);
        }
        counts[level] += 1;
    }
    let mut i = 0;
    while i < counts.len() {
        if counts[i] >= 2 && i + 1 >= counts.len() {
            counts.resize(i + 2, 0);
            counts[i + 1] += counts[i] / 2;
        }
        i += 1;
    }
    (counts.len() - 1) as u32
}

pub fn drains(chest_stalled: bool) -> bool {
    !chest_stalled
}

pub fn stalling_after_tick(duration: i32) -> i32 {
    if duration > 0 {
        duration - 1
    } else {
        duration
    }
}

pub fn cooldown_left(cooldown: i32, harden: i32, fray: i32, tick: u64) -> i32 {
    let quarters = i64::from(harden) - i64::from(fray);
    let step = if quarters >= 0 {
        1 + i32::from(((tick % 4) as i64) < quarters)
    } else {
        1 - i32::from(((tick % 8) as i64) < -quarters)
    };
    (cooldown - step).max(0)
}
