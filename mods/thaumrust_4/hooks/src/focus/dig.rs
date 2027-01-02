use crate::{stack, wand};
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::focus::{FocusKind, FocusStack};

const TOOL: &str = "minecraft:diamond_pickaxe";
const AIR: &str = "minecraft:air";
const BASE_TICKS: f32 = 30.0;
const MAX_TICKS: i32 = 1200;
const REACH: i32 = 60;
const STEP: f64 = 0.1;
const SOUND_EVERY: i32 = 5;
const TRADE_KEY: &str = "trade";
const TRADE_AREA: usize = 8;

type Dig = HashMap<u128, ([i32; 3], i32)>;

static DIG: Mutex<Option<Dig>> = Mutex::new(None);

fn dig() -> MutexGuard<'static, Option<Dig>> {
    DIG.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn stop(player: u128) {
    if let Some(map) = dig().as_mut() {
        map.remove(&player);
    }
}

pub fn look(game: &Game<'_>) -> Option<[i32; 3]> {
    let [eye, view] = game.sight()?;
    (1..=REACH)
        .map(|i| {
            let t = f64::from(i) * STEP;
            std::array::from_fn::<i32, 3, _>(|k| (eye[k] + view[k] * t).floor() as i32)
        })
        .find(|p| game.native_block(*p) != AIR)
}

fn plain(game: &Game<'_>, pos: [i32; 3]) -> bool {
    let id = game.native_block(pos);
    game.is_loaded(pos) && id != AIR && !id.contains("ward") && game.item_slots(pos).is_empty()
}

fn breakable(game: &Game<'_>, pos: [i32; 3], tool: &ItemStack) -> bool {
    plain(game, pos)
        && game
            .level
            .block_break_speed(&*game.host, pos, Some(tool))
            .is_some_and(|s| s > 0.0)
}

pub fn tick(host: &mut dyn ServerHost, player: u128) -> bool {
    let Some(focus) = wand::held(host, player).and_then(|w| w.focus) else {
        return false;
    };
    if !matches!(focus.kind, FocusKind::Excavation) {
        return false;
    }
    let Some(mut game) = Game::new(host).map(|g| g.with_player(player, None)) else {
        return false;
    };
    let Some(target) = look(&game) else {
        stop(player);
        return true;
    };
    let (pos, done) = match dig().as_ref().and_then(|m| m.get(&player).copied()) {
        Some((p, n)) if p == target => (p, n),
        _ => (target, 0),
    };
    let Some(key) = game.key(TOOL) else {
        return false;
    };
    let Some(item) = ItemStack::new(key, 1) else {
        return false;
    };
    if !breakable(&game, pos, &item) {
        stop(player);
        return false;
    }
    let speed = game
        .level
        .block_break_speed(&*game.host, pos, Some(&item))
        .unwrap_or(1.0)
        .max(0.01);
    let total = ((BASE_TICKS / speed).ceil() as i32).clamp(1, MAX_TICKS);
    if done == 0 && !wand::pay(game.host, player, &focus.total_cost()) {
        stop(player);
        return false;
    }
    let tool = game.stack(&item);
    let done = done + 1;
    if done < total {
        if done % SOUND_EVERY == 0 {
            let at: [f64; 3] = std::array::from_fn(|k| f64::from(pos[k]) + 0.5);
            game.play_sound("minecraft:block.stone.hit", at, 0.25, 1.0);
        }
        dig()
            .get_or_insert_with(HashMap::new)
            .insert(player, (pos, done));
        return true;
    }
    stop(player);
    break_area(&mut game, pos, &item, &tool, &focus);
    true
}

fn block_loot(game: &mut Game<'_>, pos: [i32; 3], tool: &Stack, focus: &FocusStack) -> Vec<Stack> {
    if focus.rank("silk_touch") > 0 {
        return vec![Stack {
            item: game.native_block(pos),
            count: 1,
            damage: 0,
            extra: None,
        }];
    }
    game.block_drops_with(pos, tool)
}

fn break_area(
    game: &mut Game<'_>,
    pos: [i32; 3],
    item: &ItemStack,
    tool: &Stack,
    focus: &FocusStack,
) {
    let rounds = 1 + i32::from(focus.rank("treasure"));
    let mut drops = Vec::new();
    for _ in 0..rounds {
        drops.extend(block_loot(game, pos, tool, focus));
    }
    game.set_block(pos, AIR);
    let radius = i32::from(focus.rank("enlarge").min(2));
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                let p = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if p != pos && breakable(game, p, item) {
                    drops.extend(block_loot(game, p, tool, focus));
                    game.set_block(p, AIR);
                }
            }
        }
    }
    for stack in drops {
        game.pop_resource(pos, stack);
    }
}

pub fn sneak_pick(game: &mut Game<'_>) -> bool {
    let Some(target) = look(game) else {
        return false;
    };
    let Some(held) = game.held().and_then(|s| game.engine(s)) else {
        return false;
    };
    let mut item = held;
    stack::write(&mut item, TRADE_KEY, &game.native_block(target));
    let next = game.stack(&item);
    game.set_held(&next);
    true
}

pub fn trade(game: &mut Game<'_>, player: u128, focus: &FocusStack) -> bool {
    let Some(target) = look(game) else {
        return false;
    };
    let Some(held) = game.held().and_then(|s| game.engine(s)) else {
        return false;
    };
    let Some(want) = stack::read::<String>(&held, TRADE_KEY) else {
        return false;
    };
    let cur = game.native_block(target);
    if cur == want || !plain(game, target) {
        return false;
    }
    let mut cells = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([target]);
    seen.insert(target);
    while let Some(p) = queue.pop_front() {
        if cells.len() > TRADE_AREA * usize::from(focus.rank("architect")) {
            break;
        }
        if game.native_block(p) != cur || !plain(game, p) {
            continue;
        }
        cells.push(p);
        for d in 0..3 {
            for s in [-1, 1] {
                let mut n = p;
                n[d] += s;
                if seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
    }
    let Some(key) = game.key(&want) else {
        return false;
    };
    let mut need = cells.len() as u32;
    let mut taken = Vec::new();
    for i in 0..36usize {
        if need == 0 {
            break;
        }
        let Some(s) = game.slot(i) else {
            continue;
        };
        if s.item != want {
            continue;
        }
        let have = s.count;
        let take = have.min(need);
        need -= take;
        taken.push((i, have - take));
    }
    if need > 0 {
        return false;
    }
    let tool = game
        .key(TOOL)
        .and_then(|k| ItemStack::new(k, 1))
        .map(|i| game.stack(&i));
    for _ in &cells {
        if !wand::pay(game.host, player, &focus.total_cost()) {
            return false;
        }
    }
    for (i, left) in taken {
        let next = if left > 0 {
            ItemStack::new(key, left).map(|s| game.stack(&s))
        } else {
            None
        };
        game.set_slot(i, next.as_ref());
    }
    for p in cells {
        if let Some(tool) = tool.as_ref() {
            for drop in game.block_drops_with(p, tool) {
                game.pop_resource(p, drop);
            }
        }
        game.set_block(p, &want);
    }
    true
}
