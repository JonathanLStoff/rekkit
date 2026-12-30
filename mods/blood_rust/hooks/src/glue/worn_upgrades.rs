use blood_rust::alchemy::effects;
use blood_rust::ritual::world::is_plant;
use blood_rust::sigil::Toggle;
use blood_rust::world::View;
use mod_api::*;
use rekkit_hooks::{Game, bridge};

use super::{acts, bound, network, sigils_two};

const SLOTS: usize = 9;
const PERIOD: i64 = 200;

fn shard_level(items: &[String]) -> i32 {
    items
        .iter()
        .map(|id| match id.as_str() {
            "blood_rust:weak_blood_shard" => 1,
            "blood_rust:demon_blood_shard" => 2,
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

fn discount(items: &[String]) -> f32 {
    items
        .iter()
        .find_map(|id| match id.as_str() {
            "blood_rust:weak_blood_orb" => Some(0.75),
            "blood_rust:apprentice_blood_orb" => Some(0.5),
            "blood_rust:magicians_blood_orb" => Some(0.25),
            "blood_rust:master_blood_orb" | "blood_rust:archmages_blood_orb" => Some(0.0),
            _ => None,
        })
        .unwrap_or(1.0)
}

fn upgrade(id: &str) -> Option<(bool, i32)> {
    Some(match id.strip_prefix("blood_rust:")? {
        "blood_letters_pack" => (true, 0),
        "divination_sigil" => (false, 25),
        "sigil_of_the_blood_lamp" | "void_sigil" | "sigil_of_magnetism" => (true, 25),
        "air_sigil"
        | "water_sigil"
        | "sigil_of_the_green_grove"
        | "sigil_of_the_assassin"
        | "sigil_of_the_fast_miner" => (true, 50),
        "lava_sigil" | "sigil_of_the_phantom_bridge" => (true, 100),
        "sigil_of_haste" | "sigil_of_the_whirlwind" => (true, 150),
        "sigil_of_supression" | "sigil_of_compression" => (true, 200),
        "harvest_goddess_sigil" => (true, 500),
        _ => return None,
    })
}

fn run(game: &mut Game<'_>, player: u128, entity: EntityRef, id: &str) {
    let toggle = match id.strip_prefix("blood_rust:").unwrap_or_default() {
        "air_sigil" => {
            entity.set_fall_distance(&mut *game.host, 0.0);
            return;
        }
        "lava_sigil" => {
            sigils_two::give(game, entity, "minecraft:fire_resistance", 2, 9);
            entity.set_remaining_fire_ticks(&mut *game.host, 0);
            return;
        }
        "water_sigil" | "sigil_of_the_assassin" => {
            sigils_two::give(game, entity, "minecraft:water_breathing", 2, 9);
            return;
        }
        "sigil_of_the_blood_lamp" => {
            sigils_two::give(game, entity, "minecraft:night_vision", 400, 9);
            return;
        }
        "sigil_of_haste" => {
            sigils_two::give(game, entity, "blood_rust:boost", 3, 1);
            return;
        }
        "sigil_of_the_fast_miner" => {
            sigils_two::give(game, entity, "minecraft:haste", 3, 1);
            return;
        }
        "sigil_of_the_whirlwind" => {
            let id = format!("blood_rust:{}", effects::PROJECTILE_PROTECT);
            sigils_two::give(game, entity, &id, 3, 1);
            return;
        }
        "sigil_of_the_green_grove" => {
            grow(game);
            return;
        }
        "sigil_of_the_phantom_bridge" => {
            let sneaking = game.is_sneaking();
            if (sneaking || entity.on_ground(&*game.host) == Some(true))
                && let Some(feet) = game.feet()
            {
                let at = feet.map(|v| v.floor() as i32);
                let down = if sneaking { -3 } else { -2 };
                sigils_two::bridge_floor(game, player, at, down);
            }
            return;
        }
        "sigil_of_magnetism" => Toggle::Magnetism,
        "sigil_of_supression" => Toggle::Suppression,
        "sigil_of_compression" => Toggle::Compression,
        "harvest_goddess_sigil" => Toggle::Harvest,
        _ => return,
    };
    sigils_two::work(game, toggle, player);
}

fn grow(game: &mut Game<'_>) {
    let Some(feet) = game.feet() else {
        return;
    };
    let x = (feet[0] - 0.5).round() as i32;
    let y = feet[1].floor() as i32;
    let z = (feet[2] - 0.5).round() as i32;
    let now = game.game_time();
    for ix in x - 5..=x + 5 {
        for iz in z - 5..=z + 5 {
            for iy in y - 2..=y + 2 {
                let pick = now + i64::from(ix) + i64::from(iy) * 31 + i64::from(iz) * 17;
                let at = [ix, iy, iz];
                if pick.rem_euclid(100) == 0
                    && acts::view(&mut *game.host, game.level)
                        .block(at)
                        .is_some_and(|cell| is_plant(&cell))
                {
                    game.level.block_random_tick(&mut *game.host, at);
                }
            }
        }
    }
}

pub(super) fn tick(game: &mut Game<'_>, player: u128, worn: &bound::Worn) {
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let inhibit = format!("blood_rust:{}", effects::INHIBIT);
    if let Some(living) = game.host.living(entity)
        && bound::effect_level(&*game.host, living, &inhibit) > 0
    {
        return;
    }
    let due = game.game_time() % PERIOD == 0;
    for (_, piece) in worn.iter().flatten() {
        let data = bridge::custom_data(piece);
        let items: Vec<String> = (0..SLOTS)
            .filter_map(|i| data.get(&format!("upgrade{i}")).cloned())
            .collect();
        let mut left = shard_level(&items);
        if left == 0 {
            continue;
        }
        let rate = discount(&items);
        let owner = network::owner_of(piece).map(|b| b.owner);
        for id in &items {
            if left == 0 {
                break;
            }
            let Some((runs, cost)) = upgrade(id) else {
                continue;
            };
            if runs {
                run(game, player, entity, id);
                left -= 1;
            }
            let cost = (cost as f32 * rate) as i32;
            if due
                && cost > 0
                && let Some(owner) = owner
            {
                network::charge(game, owner, cost);
            }
        }
    }
}
