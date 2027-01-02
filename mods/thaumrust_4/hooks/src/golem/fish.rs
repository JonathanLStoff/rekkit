use std::collections::HashMap;
use std::sync::Mutex;

use rekkit_hooks::Game;
use tc::golem::{Golem, Stack, Upgrade};
use tc::trees::Pos;

use super::act;

const TABLE: &str = "minecraft:gameplay/fishing";
const WAIT: u32 = 5;
const LUCKY: u64 = 2_654_435_761;

static WAITING: Mutex<Option<HashMap<Pos, u32>>> = Mutex::new(None);

fn count(golem: &Golem, upgrade: Upgrade) -> usize {
    golem
        .upgrades
        .iter()
        .flatten()
        .filter(|u| **u == upgrade)
        .count()
}

fn waited(home: Pos) -> bool {
    let Ok(mut map) = WAITING.lock() else {
        return false;
    };
    let ticks = map
        .get_or_insert_with(HashMap::new)
        .entry(home)
        .or_insert(0);
    *ticks += 1;
    if *ticks < WAIT {
        return false;
    }
    *ticks = 0;
    true
}

pub(super) fn run(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    if golem.carried.is_some() || !waited(golem.home) {
        return;
    }
    let air = count(golem, Upgrade::Air) as u64;
    let bonus = air > 0 && (game.game_time() as u64).wrapping_mul(LUCKY) % 10 < air;
    let rolls = if bonus { 2 } else { 1 };
    let origin = at.map(|v| f64::from(v) + 0.5);
    let mut caught = Vec::new();
    for _ in 0..rolls {
        if let Ok(Some(items)) = game.level.roll_loot(game.host, TABLE, origin, None, None) {
            caught.extend(items);
        }
    }
    let fire = count(golem, Upgrade::Fire) > 0;
    for item in caught {
        let stack = game.stack(&item);
        let stack = if fire {
            game.smelt(&stack).unwrap_or(stack)
        } else {
            stack
        };
        let held: Stack = act::carried_of(&stack);
        let take = act::room_for(golem, &held).unwrap_or(0);
        if take > 0 {
            act::absorb(
                golem,
                Stack {
                    count: take,
                    ..held.clone()
                },
            );
        }
        let left = held.count - take;
        if left > 0 {
            game.pop_resource(
                at,
                act::engine_of(&Stack {
                    count: left,
                    ..held
                }),
            );
        }
    }
}
