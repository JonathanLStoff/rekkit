use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::{Game, Stack};
use tc::aspect::AspectList;
use tc::research::scan;

use crate::{knowledge, tags};

const ITEM: &str = "thaumrust_4:thaumometer";
const HOLD_TICKS: i64 = 20;
const RELEASE_TICKS: i64 = 6;
const CAP: i32 = 100;
const SOUND: &str = "minecraft:entity.experience_orb.pickup";

struct Hold {
    first: i64,
    last: i64,
    pos: [i32; 3],
}

static HOLDS: Mutex<BTreeMap<u128, Hold>> = Mutex::new(BTreeMap::new());

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn aspects_of(id: &str) -> AspectList {
    tags::of(&Stack {
        item: id.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    })
}

fn is_thaumometer(host: &mut dyn ServerHost, stack: &ItemStack) -> bool {
    Game::new(host).is_some_and(|game| game.stack(stack).item == ITEM)
}

fn held_and_time(host: &mut dyn ServerHost, player: u128) -> Option<(i64, bool)> {
    let game = Game::new(host)?.with_player(player, None);
    let held = game.main_hand().is_some_and(|stack| stack.item == ITEM);
    Some((game.game_time(), held))
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (Some(player), Some(stack)) = (host.acting_player(), event.click.stack) else {
        return;
    };
    if !is_thaumometer(host, stack) {
        return;
    }
    let Some((now, _)) = held_and_time(host, player.uuid()) else {
        return;
    };
    let pos = event.click.pos;
    let mut holds = lock(&HOLDS);
    match holds.get_mut(&player.uuid()) {
        Some(hold) if hold.pos == pos && now - hold.last <= RELEASE_TICKS => hold.last = now,
        _ => {
            holds.insert(
                player.uuid(),
                Hold {
                    first: now,
                    last: now,
                    pos,
                },
            );
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, player: u128) {
    let Some((start, last, pos)) = lock(&HOLDS).get(&player).map(|h| (h.first, h.last, h.pos))
    else {
        return;
    };
    let Some((now, held)) = held_and_time(host, player) else {
        return;
    };
    if !held || now - last > RELEASE_TICKS {
        lock(&HOLDS).remove(&player);
        return;
    }
    if now - start < HOLD_TICKS {
        return;
    }
    lock(&HOLDS).remove(&player);
    scan_block(host, player, pos);
}

fn scan_block(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let Some(id) = Game::new(host).map(|game| game.native_block(pos)) else {
        return;
    };
    let list = aspects_of(&id);
    let Some((ok, fresh)) = knowledge::change(host, player, |know| {
        let before = know.scans.len();
        let ok = scan(know, &id, &list, true, CAP);
        (ok, know.scans.len() > before)
    }) else {
        return;
    };
    let line = if list.is_empty() {
        "This object is unknown to you."
    } else if !ok {
        "You must learn the parts of this object's aspects first."
    } else if fresh {
        "You learn something new from this object."
    } else {
        "You have already scanned this object."
    };
    if let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) {
        game.native_chat(line);
        game.play_sound(
            SOUND,
            [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ],
            0.2,
            0.45,
        );
    }
}
