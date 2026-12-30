use rekkit_core::inventory::ItemStack;

use super::recipe::PROGRESS_NEEDED;
use crate::flask::{self, Flask};

pub const SLOTS: usize = 7;

pub const OUTPUT: usize = 6;
const FLASK: &str = "blood_magic:potion_flask";
const BLANK_SLATE: &str = "blood_magic:blank_slate";
const COMBINATION: &str = "blood_magic:combinational_catalyst";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    Recipe,

    Concentrate(i32),

    Lengthen(i32),

    Bind,

    Throw,

    Fill,

    Combine,

    Nothing,
}

fn first<T>(slots: &[Option<ItemStack>; SLOTS], pick: impl Fn(&str) -> Option<T>) -> Option<T> {
    slots[1..=5]
        .iter()
        .flatten()
        .find_map(|stack| pick(&stack.item_id))
}

pub fn catalyst(item: &str) -> Option<(i32, bool)> {
    Some(match item {
        "blood_magic:mundane_power_catalyst" => (1, true),
        "blood_magic:average_power_catalyst" => (2, true),
        "blood_magic:greater_power_catalyst" => (3, true),
        "blood_magic:mundane_lengthening_catalyst" => (1, false),
        "blood_magic:average_lengthening_catalyst" => (2, false),
        "blood_magic:greater_lengthening_catalyst" => (3, false),
        _ => return None,
    })
}

pub fn bind_chance(item: &str, potions: i32) -> Option<f32> {
    let base = match item {
        "blood_magic:weak_binding_agent" => 0.4,
        "blood_magic:standard_binding_agent" => 0.65,
        _ => return None,
    };
    Some(base_pow(base, potions))
}

fn base_pow(base: f64, potions: i32) -> f32 {
    base.powi(potions) as f32
}

pub fn fill_amount(item: &str, potions: i32, roll: f32) -> Option<i32> {
    Some(match item {
        "blood_magic:weak_filling_agent" => match potions {
            0 => 8,
            1 | 2 if roll > 0.5 => 4 - potions,
            1 | 2 => 3 - potions,
            _ => 0,
        },
        "blood_magic:standard_filling_agent" => match potions {
            0 => 8,
            1..=3 => (4.0 * (0.5_f64.powi(potions - 1) + 0.01)) as i32,
            _ => 0,
        },
        "blood_magic:enhanced_filling_agent" => match potions {
            0 => 8,
            1 => 6,
            2 => 4,
            3 => 3,
            4 | 5 => 2,
            _ => 0,
        },
        _ => return None,
    })
}

pub fn branch(slots: &[Option<ItemStack>; SLOTS]) -> Branch {
    let flask = first(slots, |id| (id == FLASK).then_some(())).is_some();
    let ingredient = first(slots, |id| flask::ingredient(id).map(|_| ())).is_some();
    if flask && ingredient {
        if let Some((level, power)) = first(slots, catalyst) {
            return if power {
                Branch::Concentrate(level)
            } else {
                Branch::Lengthen(level)
            };
        }
        if first(slots, |id| bind_chance(id, 0).map(|_| ())).is_some() {
            return Branch::Bind;
        }
        return Branch::Nothing;
    }
    if flask && first(slots, |id| (id == BLANK_SLATE).then_some(())).is_some() {
        return Branch::Throw;
    }
    if flask && first(slots, |id| fill_amount(id, 0, 0.0).map(|_| ())).is_some() {
        return Branch::Fill;
    }
    if flask && first(slots, |id| (id == COMBINATION).then_some(())).is_some() {
        return Branch::Combine;
    }
    Branch::Recipe
}

pub fn potion_result(
    branch: Branch,
    flask: &Flask,
    ingredient: &str,
    agent: &str,
    success: f32,
) -> Option<Flask> {
    let held = |next: Option<Flask>| next.unwrap_or_else(|| flask.clone());
    let effect = flask::ingredient(ingredient).map(|(effect, _)| effect);
    match branch {
        Branch::Concentrate(level) => effect.map(|e| held(flask.strengthen(e, level))),
        Branch::Lengthen(level) => effect.map(|e| held(flask.lengthen(e, level))),
        Branch::Bind => {
            let chance = bind_chance(agent, flask.effects.len() as i32).unwrap_or(0.0);
            (success < chance).then(|| held(flask.add_ingredient(ingredient)))
        }
        Branch::Throw => Some(held(flask.make_throwable())),
        Branch::Combine => flask.combine(),
        Branch::Recipe | Branch::Fill | Branch::Nothing => Some(flask.clone()),
    }
}

pub fn done(progress: u32) -> bool {
    progress >= PROGRESS_NEEDED
}
