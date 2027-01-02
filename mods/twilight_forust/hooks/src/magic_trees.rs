use crate::items::magnet::pull_ray;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::{SlotView, Stack};

const TIMEWOOD_CLOCK: &str = "twilight_forust:timewood_clock";
const TRANSFORMATION_HEART: &str = "twilight_forust:heart_of_transformation";
const MINEWOOD_CORE: &str = "twilight_forust:minewood_core";
const SORTINGWOOD_ENGINE: &str = "twilight_forust:sortingwood_engine";
const HEARTS: [&str; 4] = [
    TIMEWOOD_CLOCK,
    TRANSFORMATION_HEART,
    MINEWOOD_CORE,
    SORTINGWOOD_ENGINE,
];
const ACTIVE: &str = "active";
const CLICK: &str = "minecraft:block.lever.click";
const CLICK_VOLUME: f32 = 0.3;
const CLICK_PITCH: f32 = 0.6;
const PERIOD: i64 = 20;
const HALF: i32 = 16;
const CORE_CLICK_VOLUME: f32 = 0.1;
const CORE_CLICK_PITCH: f32 = 0.5;
const SAMPLES: u32 = 480;
const ENCHANTED_FOREST: &str = "twilight_forust:enchanted_forest";
const PORTAL_SOUND: &str = "minecraft:entity.enderman.teleport";
const PORTAL_VOLUME: f32 = 0.1;
const PORTAL_PITCH: f32 = 1.0;

struct Heart;

#[mod_api::horizon_part]
impl BlockPart for Heart {}

#[mod_api::horizon_part]
impl BlockEntityPart for Heart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if HEARTS.contains(&event.block) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        if game.native_block_property(pos, ACTIVE).as_deref() != Some("true")
            || !game.is_loaded(pos)
        {
            return;
        }
        let block = game.native_block(pos);
        if block == TRANSFORMATION_HEART {
            transformation_core(&mut game, pos);
            return;
        }
        if game.game_time() % PERIOD != 0 {
            return;
        }
        match block.as_str() {
            TIMEWOOD_CLOCK => time_core(&mut game, pos),
            MINEWOOD_CORE => miner_core(&mut game, pos),
            SORTINGWOOD_ENGINE => sorting_core(&mut game, pos),
            _ => {}
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("magic_tree_heart")
        .blocks(&HEARTS)
        .build();
    if let Err(error) = r.block_entity_part(&entity, Heart) {
        log::error!("twilight_forust magic tree hearts: {error:?}");
    }
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let pos = event.click.pos;
    if !HEARTS.contains(&game.native_block(pos).as_str()) {
        return;
    }
    if event.click.hand != Hand::Main {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Success;
        return;
    }
    let next = if game.native_block_property(pos, ACTIVE).as_deref() == Some("true") {
        "false"
    } else {
        "true"
    };
    game.native_set_block_property(pos, ACTIVE, next);
    game.play_sound(CLICK, centre(pos), CLICK_VOLUME, CLICK_PITCH);
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

struct Roll(u64);

impl Roll {
    fn new(time: i64, pos: [i32; 3]) -> Self {
        let mixed = (time as u64)
            ^ (u64::from(pos[0] as u32) << 40)
            ^ (u64::from(pos[1] as u32) << 20)
            ^ u64::from(pos[2] as u32);
        Self(mixed | 1)
    }

    fn below(&mut self, bound: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound.max(1))).unwrap_or(0)
    }

    fn span(&mut self) -> i32 {
        self.below(32) as i32 - HALF
    }

    fn reach(&mut self) -> i32 {
        self.below(64) as i32 - 2 * HALF
    }
}

fn time_core(game: &mut Game<'_>, pos: [i32; 3]) {
    let mut roll = Roll::new(game.game_time(), pos);
    for _ in 0..SAMPLES {
        let at = [
            pos[0] + roll.span(),
            pos[1] + roll.span(),
            pos[2] + roll.span(),
        ];
        if game.is_loaded(at) {
            game.level.block_random_tick(game.host, at);
        }
    }
    game.play_sound(CLICK, centre(pos), CORE_CLICK_VOLUME, CORE_CLICK_PITCH);
}

fn transformation_core(game: &mut Game<'_>, pos: [i32; 3]) {
    let mut roll = Roll::new(game.game_time(), pos);
    let dx = roll.span();
    let dz = roll.span();
    if game.game_time() % PERIOD == 0 {
        game.play_sound(CLICK, centre(pos), CORE_CLICK_VOLUME, CORE_CLICK_PITCH);
    }
    if dx * dx + dz * dz >= HALF * HALF {
        return;
    }
    let (bottom, top) = game.native_world_height();
    let x = pos[0] + dx;
    let z = pos[2] + dz;
    if game.is_loaded([x, bottom, z]) {
        let _ = game.level.fill_biome(
            game.host,
            [x, bottom, z],
            [x + 1, top, z + 1],
            ENCHANTED_FOREST,
        );
    }
}

fn miner_core(game: &mut Game<'_>, pos: [i32; 3]) {
    let mut roll = Roll::new(game.game_time(), pos);
    let target = [roll.reach(), roll.reach(), roll.reach()];
    let length = target
        .iter()
        .map(|v| f64::from(*v).powi(2))
        .sum::<f64>()
        .sqrt();
    if length == 0.0 {
        return;
    }
    let dir = target.map(|v| f64::from(v) / length);
    let eye = centre(pos);
    if pull_ray(game, eye, dir).is_some() {
        game.play_sound(PORTAL_SOUND, eye, PORTAL_VOLUME, PORTAL_PITCH);
    }
}

fn copy(stack: &Stack, count: u32) -> Stack {
    Stack {
        item: stack.item.clone(),
        count,
        damage: stack.damage,
        extra: stack.extra.clone(),
    }
}

fn move_into(
    game: &mut Game<'_>,
    destination: [i32; 3],
    source: [i32; 3],
    slot: usize,
    stack: Stack,
) -> u32 {
    let count = stack.count;
    let left = game
        .native_insert_item(destination, Direction::Up, stack)
        .map_or(0, |rest| rest.count);
    let inserted = count - left;
    if inserted > 0 {
        game.native_extract_item(source, Direction::Up, slot, inserted);
    }
    inserted
}

struct Chest {
    at: [i32; 3],
    slots: Vec<SlotView>,
}

fn sorting_core(game: &mut Game<'_>, pos: [i32; 3]) {
    let mut chests = Vec::new();
    for dx in -HALF..HALF {
        for dy in -HALF..HALF {
            for dz in -HALF..HALF {
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if !game.is_loaded(at) {
                    continue;
                }
                if let Some(slots) = game.native_container_slots(at, Direction::Up) {
                    chests.push(Chest { at, slots });
                }
            }
        }
    }
    let mut stacks = Vec::new();
    for (ci, chest) in chests.iter().enumerate() {
        for (si, slot) in chest.slots.iter().enumerate() {
            if slot.stack.is_some() {
                stacks.push((ci, si));
            }
        }
    }
    if stacks.is_empty() {
        return;
    }
    let mut roll = Roll::new(game.game_time(), pos);
    let (ci, si) = stacks[roll.below(stacks.len() as u32) as usize];
    let Some(picked) = chests[ci].slots[si].stack.as_ref() else {
        return;
    };
    let item = picked.item.clone();
    let whole = Stack {
        item: picked.item.clone(),
        count: picked.count,
        damage: picked.damage,
        extra: picked.extra.clone(),
    };
    let total = whole.count;
    let source_slot = chests[ci].slots[si].slot;
    let source = chests[ci].at;

    let mut best = None;
    let mut best_score = 0;
    for (index, chest) in chests.iter().enumerate() {
        let score = chest
            .slots
            .iter()
            .filter_map(|slot| slot.stack.as_ref())
            .filter(|stack| stack.item == item)
            .count();
        if score > best_score {
            best_score = score;
            best = Some(index);
        }
    }
    let Some(target) = best else {
        return;
    };
    if target == ci || !chests[target].slots.iter().any(|slot| slot.stack.is_none()) {
        return;
    }
    let destination = chests[target].at;
    let moved = move_into(game, destination, source, source_slot, copy(&whole, total));
    if moved != total {
        return;
    }
    let max = game
        .engine(&whole)
        .and_then(|engine| game.host.max_stack_size(engine.item()))
        .unwrap_or(1);
    let mut held = moved;
    for (other_index, chest) in chests.iter().enumerate() {
        for slot in &chest.slots {
            let Some(other) = slot.stack.as_ref() else {
                continue;
            };
            if (other_index, slot.slot) == (ci, source_slot)
                || other.item != item
                || other.damage != whole.damage
                || other.extra != whole.extra
                || held + other.count > max
            {
                continue;
            }
            held += move_into(
                game,
                destination,
                chest.at,
                slot.slot,
                copy(other, other.count),
            );
        }
    }
}
