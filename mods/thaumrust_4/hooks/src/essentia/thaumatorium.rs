use super::{UP, cancel, offer, place, take};
use crate::{index, knowledge, wand};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use tc::aspect::AspectList;
use tc::crucible::Recipe;

pub const BASE: &str = "thaumrust_4:thaumatorium";
const CONSTRUCT: &str = "thaumrust_4:alchemical_construct";
const CRUCIBLE: &str = "thaumrust_4:crucible";
const MATRIX: &str = "thaumrust_4:mnemonic_matrix";
const RESEARCH: &str = "THAUMATORIUM";
const KEY: &str = "Thaumatorium";
const SLOTS: usize = 1;
const HEATERS: [&str; 4] = [
    "minecraft:fire",
    "minecraft:soul_fire",
    "minecraft:lava",
    "minecraft:flowing_lava",
];
const FORM_COST: [(&str, i32); 3] = [("ignis", 15), ("ordo", 30), ("aqua", 30)];
const DIRS: [(&str, [i32; 3]); 4] = [
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
    ("east", [1, 0, 0]),
];
const DEFAULT_FACING: &str = "north";
const CHECK: i64 = 40;
const STEP: i64 = 5;
const BASE_QUEUE: usize = 1;
const PER_MATRIX: usize = 2;
const MAX_QUEUE: usize = 17;

static RECIPES: OnceLock<Vec<Recipe>> = OnceLock::new();

fn recipes() -> &'static [Recipe] {
    RECIPES.get_or_init(|| {
        index::CRUCIBLE
            .iter()
            .map(|(_, text)| Recipe::parse(text).expect("thaumrust_4 crucible recipe"))
            .collect()
    })
}

fn no_tags(_: &str, _: &str) -> bool {
    false
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    queue: Vec<usize>,
    held: BTreeMap<String, i32>,
    current: Option<usize>,
    heated: bool,
}

fn dir(facing: &str) -> [i32; 3] {
    DIRS.iter()
        .find(|(name, _)| *name == facing)
        .map_or([1, 0, 0], |(_, d)| *d)
}

fn sides(pos: [i32; 3], skip: Option<&str>) -> Vec<[i32; 3]> {
    DIRS.iter()
        .filter(|(name, _)| Some(*name) != skip)
        .flat_map(|(_, d)| [0, 1].map(|h| [pos[0] + d[0], pos[1] + h, pos[2] + d[2]]))
        .collect()
}

fn matrices(game: &Game<'_>, pos: [i32; 3]) -> usize {
    sides(pos, None)
        .into_iter()
        .filter(|p| game.native_block(*p) == MATRIX)
        .count()
}

fn cap(game: &Game<'_>, pos: [i32; 3]) -> usize {
    (BASE_QUEUE + PER_MATRIX * matrices(game, pos)).min(MAX_QUEUE)
}

fn pull(game: &mut Game<'_>, pos: [i32; 3], facing: &str, aspect: &str) -> bool {
    sides(pos, Some(facing)).into_iter().any(|npos| {
        offer(&mut *game.host, npos, UP)
            .is_some_and(|o| o.output && o.amount > 0 && o.aspect.as_deref() == Some(aspect))
            && take(&mut *game.host, npos, UP, aspect, 1) == 1
    })
}

fn step(
    game: &mut Game<'_>,
    pos: [i32; 3],
    facing: &str,
    saved: &mut Saved,
    items: &mut [Option<ItemStack>],
) {
    let input = items
        .first()
        .and_then(Option::as_ref)
        .map(|s| game.stack(s).item);
    if saved.current.is_none() {
        let Some(item) = &input else {
            return;
        };
        saved.current = saved
            .queue
            .iter()
            .copied()
            .find(|&i| recipes()[i].catalyst_matches(item, no_tags));
    }
    let Some(index) = saved.current else {
        return;
    };
    let recipe = &recipes()[index];
    let missing = recipe
        .aspects
        .iter()
        .find(|(tag, need)| saved.held.get(*tag).copied().unwrap_or(0) < **need)
        .map(|(tag, _)| tag.clone());
    match missing {
        Some(aspect) => {
            if pull(game, pos, facing, &aspect) {
                *saved.held.entry(aspect).or_insert(0) += 1;
            }
        }
        None => {
            if input.is_none() {
                return;
            }
            let step = dir(facing);
            let front = [pos[0] + step[0], pos[1], pos[2] + step[2]];
            let out = Stack {
                item: recipe.result.id.clone(),
                count: recipe.result.count,
                damage: 0,
                extra: None,
            };
            if !place(game, front, out) {
                return;
            }
            if let Some(slot) = items.first_mut() {
                *slot = slot.take().and_then(|s| s.shrink(1));
            }
            saved.held.clear();
            saved.current = None;
        }
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block_property(pos, "half").as_deref() != Some("lower") {
        return;
    }
    let time = game.game_time();
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_else(|| DEFAULT_FACING.to_owned());
    let view = &mut *event.entity;
    let mut saved: Saved = machine::get(&view.nbt, KEY).unwrap_or_default();
    if time % CHECK == 0 {
        saved.heated = HEATERS.contains(&game.native_block([pos[0], pos[1] - 2, pos[2]]).as_str());
        saved.queue.truncate(cap(&game, pos));
    }
    if time % STEP == 0 && saved.heated && game.native_neighbor_signal(pos) == 0 {
        step(&mut game, pos, &facing, &mut saved, &mut view.items);
    }
    machine::put(&mut view.nbt, KEY, &saved);
}

fn find(game: &Game<'_>, pos: [i32; 3]) -> Option<[i32; 3]> {
    let at = |dy: i32| game.native_block([pos[0], pos[1] + dy, pos[2]]);
    if at(0) != CONSTRUCT {
        return None;
    }
    if at(1) == CONSTRUCT && at(-1) == CRUCIBLE {
        return Some(pos);
    }
    if at(-1) == CONSTRUCT && at(-2) == CRUCIBLE {
        return Some([pos[0], pos[1] - 1, pos[2]]);
    }
    None
}

pub fn form(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let Some(base) = Game::new(host).and_then(|game| find(&game, pos)) else {
        return false;
    };
    if !knowledge::knows(player, RESEARCH) {
        return false;
    }
    let mut cost = AspectList::new();
    for (tag, n) in FORM_COST {
        cost.add(tag, n);
    }
    if !wand::pay_whole(host, player, &cost) {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    let top = [base[0], base[1] + 1, base[2]];
    for (at, half) in [(base, "lower"), (top, "upper")] {
        game.set_block(at, BASE);
        game.native_set_block_property(at, "half", half);
        game.native_set_block_property(at, "facing", DEFAULT_FACING);
    }
    true
}

fn read(game: &mut Game<'_>, base: [i32; 3]) -> Saved {
    game.native_with_mod_block_entity(base, |o| machine::get(&o.nbt, KEY).unwrap_or_default())
        .unwrap_or_default()
}

fn write(game: &mut Game<'_>, base: [i32; 3], saved: &Saved) {
    game.native_with_mod_block_entity(base, |o| machine::put(&mut o.nbt, KEY, saved));
}

pub fn right_click(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    if game.native_block(pos) != BASE {
        return;
    }
    let base = if game.native_block_property(pos, "half").as_deref() == Some("upper") {
        [pos[0], pos[1] - 1, pos[2]]
    } else {
        pos
    };
    let Some(item) = game.held().map(|s| s.item.clone()) else {
        return;
    };
    let mut saved = read(&mut game, base);
    let limit = cap(&game, base);
    let queue_next = recipes().iter().enumerate().find(|(i, r)| {
        r.catalyst_matches(&item, no_tags)
            && !saved.queue.contains(i)
            && knowledge::knows(player, &r.research)
    });
    let queued = saved
        .queue
        .iter()
        .any(|&i| recipes()[i].catalyst_matches(&item, no_tags));
    if let Some((i, _)) = queue_next.filter(|_| saved.queue.len() < limit) {
        saved.queue.push(i);
        write(&mut game, base, &saved);
        cancel(event);
        game.sync(base);
        return;
    }
    let empty = game.item_slots(base).first().is_some_and(|s| s.is_none());
    if !queued || !empty {
        return;
    }
    let one = Stack {
        item,
        count: 1,
        damage: 0,
        extra: None,
    };
    let Some(stack) = game.engine(&one) else {
        return;
    };
    if game.set_item_slot(base, 0, Some(stack)) {
        game.consume_held();
        cancel(event);
        game.sync(base);
    }
}

struct Base;

#[mod_api::horizon_part]
impl BlockPart for Base {}

#[mod_api::horizon_part]
impl BlockEntityPart for Base {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }
}

fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        menu: None,
        inputs: (0..SLOTS).collect(),
        outputs: Vec::new(),
        faces: std::array::from_fn(|_| (0..SLOTS).collect()),
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("thaumatorium")
        .blocks(&["thaumatorium"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Base) {
        log::error!("{BASE}: {error:?}");
    }
    let block = r.block_key(BASE);
    r.block_container(&block, container());
}
