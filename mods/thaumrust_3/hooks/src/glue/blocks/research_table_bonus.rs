//! What stands around a research table, for the bonuses of the aspects it offers. The numbers are in
//! `tc::research_table::bonus`; `research_table` asks once per change of the contents, never each tick.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use tc::aspects::aspect::Aspect;
use tc::research_table::bonus::{
    BLOCK_REACH, Bonuses, LIVING_REACH, Living, Place, Step, block, is_day, living, place,
};

use super::research_table;

pub fn register(_: &mut dyn Registrar) {
    research_table::bonuses_with(around);
}

/// The ids of what jumped or was knocked since the last tick of its level: `Entity#isAirBorne`, which the
/// original's entity tracker clears after the block entities have ticked. Being off the ground is not enough.
///
/// Each with the time since when no part of a level that ticked had it.
static AIRBORNE: Mutex<Option<Airborne>> = Mutex::new(None);

type Airborne = HashMap<u32, Option<i64>>;

/// Every part of a level ticks in this time: what none of them has is gone.
const GONE_TICKS: u64 = 20;

fn airborne() -> MutexGuard<'static, Option<Airborne>> {
    AIRBORNE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `living_jump`, `player_jump` and `living_knockback`.
pub fn left_the_ground(entity: u32) {
    airborne().get_or_insert_default().insert(entity, None);
}

/// `level_tick_post` on a server: those in this level, and those that are gone, are airborne no more.
pub fn tick(host: &dyn ServerHost, level: LevelRef) {
    if let Some(ids) = &mut *airborne() {
        let now = level.game_time(host).unwrap_or(0);
        ids.retain(|&id, missing| {
            let there = host.entity(id).and_then(|entity| entity.level(host));
            stays(missing, there.map(|there| there == level), now)
        });
    }
}

/// Whether one is still airborne after a part of a level ticked. `here` says whether it is in that level, `None`
/// where this part does not have it: it can be another part's.
fn stays(missing: &mut Option<i64>, here: Option<bool>, now: i64) -> bool {
    match here {
        Some(true) => false,
        Some(false) => {
            *missing = None;
            true
        }
        None => now.abs_diff(*missing.get_or_insert(now)) < GONE_TICKS,
    }
}

pub fn stopped() {
    *airborne() = None;
}

fn around(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    aspects: &[Aspect],
) -> Vec<f32> {
    let host = &*host;
    let mut bonuses = Bonuses::of(aspects);
    bonuses.add_all(place(place_of(host, level, pos)));
    add_living(host, level, pos, &mut bonuses);
    add_blocks(host, level, pos, &mut bonuses);
    bonuses.sums()
}

fn place_of(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> Place {
    let above = [x, y + 1, z];
    let light = |layer| level.brightness(host, layer, above).unwrap_or(0);
    let darken = level.get_sky_darken(host).unwrap_or(0);
    Place {
        y,
        day: is_day(darken),
        light: light(LightLayer::Block).max(light(LightLayer::Sky) - darken),
        sky: level.can_see_sky(host, above) == Some(true),
        raining: level.is_raining(host) == Some(true),
        thundering: level.is_thundering(host) == Some(true),
    }
}

fn add_living(host: &dyn Host, level: LevelRef, pos: [i32; 3], bonuses: &mut Bonuses) {
    let low = pos.map(|at| f64::from(at) - LIVING_REACH);
    let high = pos.map(|at| f64::from(at + 1) + LIVING_REACH);
    let effects = [
        "minecraft:poison",
        "minecraft:regeneration",
        "minecraft:resistance",
        "minecraft:night_vision",
        "minecraft:nausea",
    ]
    .map(|id| host.effect_key(id));
    for entity in level.entities_in(host, low, high).unwrap_or_default() {
        let (Some(body), Some(kind)) = (host.living(entity), entity.kind(host)) else {
            continue;
        };
        let kind = kind.id(host);
        // The engine takes it for a living thing.
        if kind == "minecraft:armor_stand" {
            continue;
        }
        let [poisoned, regenerating, resistant, night_vision, nauseous] =
            effects.map(|key| key.is_some_and(|key| body.effect(host, key).is_some()));
        let health = body.max_health(host).zip(body.health(host));
        let airborne = airborne()
            .as_ref()
            .is_some_and(|ids| ids.contains_key(&entity.id()));
        bonuses.add_all(living(Living {
            kind: &kind,
            airborne,
            hurt: health.is_some_and(|(most, left)| most > left),
            undead: host.entity_type_in_tag(&kind, "minecraft:undead"),
            poisoned,
            regenerating,
            resistant,
            night_vision,
            nauseous,
        }));
    }
}

fn add_blocks(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3], bonuses: &mut Bonuses) {
    // The 9261 blocks are of a few kinds: each kind is looked up in the table once.
    let mut known: HashMap<BlockKey, Option<Step>> = HashMap::new();
    let reach = -BLOCK_REACH..=BLOCK_REACH;
    for dx in reach.clone() {
        for dz in reach.clone() {
            for dy in reach.clone() {
                let Some(key) = level.block(host, [x + dx, y + dy, z + dz]) else {
                    continue;
                };
                let step = known.entry(key).or_insert_with(|| {
                    block(&key.id(host), |tag| {
                        host.block_in_tag(key, tag) == Some(true)
                    })
                });
                if let Some(step) = step {
                    bonuses.add(step);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_jumped_is_airborne_until_it_is_cleared() {
        left_the_ground(7);
        assert!(airborne().as_ref().is_some_and(|ids| ids.contains_key(&7)));
        stopped();
        assert!(airborne().is_none());
    }

    #[test]
    fn it_stays_airborne_until_its_own_part_of_the_level_ticks() {
        let mut missing = None;
        assert!(stays(&mut missing, None, 100));
        assert!(!stays(&mut missing, Some(true), 100));
        // It is in another level.
        assert!(stays(&mut missing, Some(false), 119));
        // What no part has is gone.
        assert!(stays(&mut missing, None, 200));
        assert!(stays(&mut missing, None, 219));
        assert!(!stays(&mut missing, None, 220));
    }
}
