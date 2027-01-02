use super::dig;
use crate::tool_data;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::Ordering;

const TRUNK_LIMIT: i32 = 50;
const LEAF_MIN: usize = 4;
const RANGE: i32 = 2500;
const LOG_TAG: &str = "minecraft:logs";
const LEAF_TAG: &str = "minecraft:leaves";
pub const PLANTS: [&str; 4] = [
    LEAF_TAG,
    "minecraft:crops",
    "minecraft:flowers",
    "minecraft:saplings",
];

pub fn tagged(host: &dyn Host, level: LevelRef, pos: [i32; 3], tags: &[&str]) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    tags.iter()
        .any(|tag| host.block_in_tag(block, tag) == Some(true))
}

pub fn fell(
    host: &mut dyn ServerHost,
    event: &mut BreakBlockEvent<'_>,
    uuid: u128,
    held: &ItemStack,
) -> bool {
    let Some(player) = host.acting_player() else {
        return false;
    };
    let entity = player.entity();
    let Some(living) = host.living(entity) else {
        return false;
    };
    let Some(game) = Game::new(host) else {
        return false;
    };
    let mut game = game.with_player(uuid, Some(held));
    if game.is_sneaking() {
        return false;
    }
    let origin = event.pos;
    if !tagged(&*game.host, game.level, origin, &[LOG_TAG]) {
        return false;
    }
    let name = game.native_block(origin);
    let Some(top) = trunk_top(&game, origin, &name) else {
        return true;
    };
    let mut leaves = 0;
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                let pos = [top[0] + dx, top[1] + dy, top[2] + dz];
                if game.is_loaded(pos) && tagged(&*game.host, game.level, pos, &[LEAF_TAG]) {
                    leaves += 1;
                }
            }
        }
    }
    if leaves < LEAF_MIN {
        return true;
    }
    let order = tree_blocks(&game, origin, &name);
    for pos in order {
        let Some(now) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
            break;
        };
        let current = tool_data::of(&now, "lumber_axe");
        if current.broken || current.damage >= current.durability() {
            break;
        }
        if !game.is_loaded(pos) || game.native_block(pos) != name {
            continue;
        }
        if !harvestable(&game, pos, &now) {
            continue;
        }
        dig::ACTIVE.store(true, Ordering::Relaxed);
        let _ = player.destroy_block(game.host, pos, true);
        dig::ACTIVE.store(false, Ordering::Relaxed);
        game.damage_held(1);
    }
    event.cancelled = true;
    true
}

fn trunk_top(game: &Game<'_>, origin: [i32; 3], name: &str) -> Option<[i32; 3]> {
    let mut top = origin;
    for _ in 0..TRUNK_LIMIT {
        let next = [top[0], top[1] + 1, top[2]];
        if !(game.is_loaded(next) && game.native_block(next) == name) {
            return Some(top);
        }
        top = next;
    }
    None
}

fn tree_blocks(game: &Game<'_>, origin: [i32; 3], name: &str) -> Vec<[i32; 3]> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    let mut order = Vec::new();
    seen.insert(origin);
    queue.push_back(origin);
    while let Some(pos) = queue.pop_front() {
        order.push(pos);
        let mut around = Vec::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                around.push([pos[0] + dx, pos[1] + 1, pos[2] + dz]);
            }
        }
        if pos == origin {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        around.push([pos[0] + dx, pos[1] + dy, pos[2] + dz]);
                    }
                }
            }
        }
        for next in around {
            if !seen.insert(next) {
                continue;
            }
            let dx = i64::from(next[0] - origin[0]);
            let dy = i64::from(next[1] - origin[1]);
            let dz = i64::from(next[2] - origin[2]);
            if 9 * dx * dx + dy * dy + 9 * dz * dz >= i64::from(RANGE) {
                continue;
            }
            if game.is_loaded(next) && game.native_block(next) == name {
                queue.push_back(next);
            }
        }
    }
    order
}

fn harvestable(game: &Game<'_>, pos: [i32; 3], held: &ItemStack) -> bool {
    let Some(state) = game.level.block_state(&*game.host, pos) else {
        return false;
    };
    let states = game.host.block_states();
    states
        .destroy_speed(state)
        .is_some_and(|hardness| hardness >= 0.0)
        && states.is_correct_tool_for_drops(state, held) == Some(true)
}
