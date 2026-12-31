use crate::essentia::cancel;
use crate::{knowledge, stack};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use std::sync::Mutex;
use tc::aspect::{ASPECTS, AspectList};
use tc::node::{Effect, Node, NodeModifier};
use tc::trees::Dice;
use tc::wand::VIS;

const BLOCK: &str = "thaumrust_4:aura_node";
const JAR: &str = "thaumrust_4:node_in_a_jar";
const JAR_RESEARCH: &str = "nodejar";
const TAPPERS: [&str; 2] = ["nodetapper1", "nodetapper2"];
const PRESERVE: &str = "nodepreserve";
const JAR_DATA: &str = "node";
const JAR_STEP_PERCENT: u32 = 75;
const AIR: &str = "minecraft:air";
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const WOOD_SLABS: [&str; 6] = [
    "minecraft:oak_slab",
    "minecraft:spruce_slab",
    "minecraft:birch_slab",
    "minecraft:jungle_slab",
    "minecraft:acacia_slab",
    "minecraft:dark_oak_slab",
];
const KEY: &str = "Node";
const GLOW: &str = "thaumrust_4:block/aura_glow";
const SWIRL: &str = "thaumrust_4:block/aura_swirl";
const UV: [f32; 4] = [0.0, 0.0, 32.0, 32.0];
const CENTRE: [f32; 3] = [0.5; 3];
const EVERY: i64 = 10;

pub(crate) struct Mix(u64);

impl Dice for Mix {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound)).unwrap_or(0)
    }
}

pub(crate) fn seed(pos: [i32; 3], time: i64) -> Mix {
    let [x, y, z] = pos.map(|v| v as u64);
    Mix(((time as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (x << 40) ^ (y << 20) ^ z) | 1)
}

fn quad_at(half: f32) -> [[f32; 3]; 4] {
    [
        [0.5 - half, 0.5 - half, 0.5],
        [0.5 + half, 0.5 - half, 0.5],
        [0.5 + half, 0.5 + half, 0.5],
        [0.5 - half, 0.5 + half, 0.5],
    ]
}

fn colour(tag: &str) -> u32 {
    ASPECTS
        .iter()
        .find(|aspect| aspect.tag == tag)
        .map_or(0xFF_FFFF, |aspect| aspect.colour)
}

fn offset(dice: &mut dyn Dice, reach: i32) -> i32 {
    dice.below((2 * reach + 1) as u32) as i32 - reach
}

fn eat(game: &mut Game<'_>, pos: [i32; 3], reach: i32, dice: &mut dyn Dice) {
    let target = [
        offset(dice, reach),
        offset(dice, reach),
        offset(dice, reach),
    ];
    let steps = target.iter().map(|v| v.abs()).max().unwrap_or(0);
    for step in 1..=steps {
        let f = f64::from(step) / f64::from(steps);
        let at = target.map(|v| (f64::from(v) * f).round() as i32);
        let at = [pos[0] + at[0], pos[1] + at[1], pos[2] + at[2]];
        let block = game.native_block(at);
        if block == "minecraft:air" || block == "minecraft:cave_air" || block == BLOCK {
            continue;
        }
        if block != "minecraft:bedrock" {
            game.set_block(at, "minecraft:air");
        }
        return;
    }
}

fn apply(host: &mut dyn ServerHost, pos: [i32; 3], effects: &[Effect], dice: &mut dyn Dice) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    for effect in effects {
        match effect {
            Effect::Vanish => {
                game.set_block(pos, "minecraft:air");
            }
            Effect::EatBlocks { reach, .. } => eat(&mut game, pos, *reach as i32, dice),
            _ => {}
        }
    }
}

const BASIC: &str = "thaumrust_4:node_stabilizer";
const ADVANCED: &str = "thaumrust_4:advanced_node_stabilizer";

fn lock_below(game: &Game<'_>, pos: [i32; 3]) -> u8 {
    let below = [pos[0], pos[1] - 1, pos[2]];
    let lock = match game.native_block(below).as_str() {
        BASIC => 1,
        ADVANCED => 2,
        _ => return 0,
    };
    if game.native_neighbor_signal(below) > 0 {
        0
    } else {
        lock
    }
}

pub struct NodePart;

#[mod_api::horizon_part]
impl BlockPart for NodePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for NodePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        let time = game.game_time();
        if time.rem_euclid(EVERY) != i64::from(event.pos[0].rem_euclid(EVERY as i32)) {
            return;
        }
        let Some(mut node) = machine::get::<Node>(&event.entity.nbt, KEY) else {
            return;
        };
        let lock = lock_below(&game, event.pos);
        if node.lock != lock {
            node.wait = 0;
            node.lock = lock;
        }
        let mut dice = seed(event.pos, time);
        let mut effects = Vec::new();
        for _ in 0..EVERY {
            effects.extend(node.step(&mut dice));
        }
        machine::put(&mut event.entity.nbt, KEY, &node);
        apply(host, event.pos, &effects, &mut dice);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        crate::hud::seen_block(event.pos, &event.entity.nbt);
        if event.block != BLOCK || !crate::hud::revealing(host) {
            return;
        }
        let Some(node) = machine::get::<Node>(&event.entity.nbt, KEY) else {
            return;
        };
        if node.aspects.is_empty() {
            return;
        }
        let yaw = host.camera().map_or(0.0, |camera| camera.yaw);
        let time = event.draw.game_time() as f32;
        let total: i32 = node.aspects.iter().map(|(_, n)| n).sum();
        let count = node.aspects.iter().count() as i32;
        let alpha = (255 / (count / 2).max(1)).min(255) as u32;
        let core = (0.1 + total as f32 / 150.0).min(0.5);
        let draw = &mut *event.draw;
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], -yaw, CENTRE);
        draw.quad(GLOW, quad_at(core), UV, 0xFFFF_FFFF);
        for (layer, (tag, amount)) in node.aspects.iter().enumerate() {
            let period = 500.0 + 50.0 * layer as f32;
            let spin = (time % period) / period * 360.0;
            let size = (0.2 + amount as f32 / 50.0).min(0.5);
            let argb = (alpha << 24) | colour(tag);
            draw.push();
            draw.rotate_about([0.0, 0.0, 1.0], spin, CENTRE);
            draw.quad(SWIRL, quad_at(size), UV, argb);
            draw.pop();
        }
        draw.pop();
    }
}

pub fn draw(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let Some(mut wand) = crate::wand::held(host, player) else {
        return;
    };
    let drawn = {
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let mut dice = seed(pos, game.game_time());
        let room = |tag: &str| wand.room_whole(tag);
        let tap = TAPPERS
            .iter()
            .filter(|key| knowledge::knows(player, key))
            .count() as i32;
        let preserve = !game.is_sneaking()
            && knowledge::knows(player, PRESERVE)
            && wand.rod != "wood"
            && wand.cap != "iron";
        let drawn = game
            .native_with_mod_block_entity(pos, |entity| {
                let mut node = machine::get::<Node>(&entity.nbt, KEY)?;
                let drawn = node.wand_draw(&mut dice, tap, preserve, &room)?;
                machine::put(&mut entity.nbt, KEY, &node);
                Some(drawn)
            })
            .flatten();
        if let (Some((tag, _)), Some([eye, _])) = (&drawn, game.sight()) {
            let c = colour(tag);
            let from = pos.map(|v| f64::from(v) + 0.5);
            if let Some(ty) = rekkit_hooks::game::DUST.get() {
                let mut dust = ParticleOptions::simple(*ty);
                dust.color = [
                    ((c >> 16) & 0xFF) as f32 / 255.0,
                    ((c >> 8) & 0xFF) as f32 / 255.0,
                    (c & 0xFF) as f32 / 255.0,
                    1.0,
                ];
                for i in 1..=4 {
                    let f = f64::from(i) / 4.0;
                    let at: [f64; 3] = std::array::from_fn(|k| from[k] + (eye[k] - from[k]) * f);
                    game.level
                        .send_particles(game.host, &dust, None, at, [0.05; 3], 0.0, 1);
                }
            }
            game.play_sound("minecraft:block.beacon.ambient", from, 0.4, 1.4);
        }
        drawn
    };
    let Some((tag, take)) = drawn else {
        return;
    };
    wand.add_vis(&tag, take * VIS);
    crate::wand::store(host, player, &wand);
}

fn glass(block: &str) -> bool {
    block == "minecraft:glass" || block.ends_with("_stained_glass")
}

fn jar_at(c: [i32; 3], dx: i32, dy: i32, dz: i32) -> [i32; 3] {
    [c[0] + dx, c[1] + dy, c[2] + dz]
}

fn jar_structure(game: &Game<'_>, c: [i32; 3]) -> bool {
    for dy in -1..=1 {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let block = game.native_block(jar_at(c, dx, dy, dz));
                let ok = if (dx, dy, dz) == (0, 0, 0) {
                    block == BLOCK
                } else {
                    glass(&block)
                };
                if !ok {
                    return false;
                }
            }
        }
    }
    (-1..=1).all(|dx| {
        (-1..=1).all(|dz| WOOD_SLABS.contains(&game.native_block(jar_at(c, dx, 2, dz)).as_str()))
    })
}

fn jar_find(game: &Game<'_>, pos: [i32; 3]) -> Option<[i32; 3]> {
    (-1..=1)
        .flat_map(move |dx| {
            (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| jar_at(pos, dx, dy, dz)))
        })
        .find(|c| jar_structure(game, *c))
}

fn jar_step(modifier: Option<NodeModifier>) -> Option<NodeModifier> {
    match modifier {
        Some(NodeModifier::Bright) => None,
        None => Some(NodeModifier::Pale),
        Some(NodeModifier::Pale | NodeModifier::Fading) => Some(NodeModifier::Fading),
    }
}

static CREATIVE: Mutex<Option<[i32; 3]>> = Mutex::new(None);

fn take_creative(pos: [i32; 3]) -> bool {
    let mut creative = CREATIVE.lock().unwrap_or_else(|e| e.into_inner());
    let hit = *creative == Some(pos);
    if hit {
        *creative = None;
    }
    hit
}

pub fn break_speed(host: &mut dyn ServerHost, event: &mut PlayerBreakSpeedEvent) {
    let Some(block) = Game::new(host).map(|game| game.native_block(event.pos)) else {
        return;
    };
    if block != JAR {
        return;
    }
    let creative = host
        .entity(event.player)
        .and_then(|entity| host.living(entity))
        .and_then(|living| living.player(&*host))
        .is_some_and(|player| player.is_creative(&*host) == Some(true));
    *CREATIVE.lock().unwrap_or_else(|e| e.into_inner()) = creative.then_some(event.pos);
}

pub fn explosion_detonate(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
    if let Some(game) = Game::new(host) {
        event.blocks.retain(|pos| game.native_block(*pos) != JAR);
    }
}

fn free_jar(
    host: &mut dyn ServerHost,
    player: u128,
    pos: [i32; 3],
    event: &mut RightClickBlockEvent<'_>,
) {
    if crate::wand::held(host, player).is_none() {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(node) = game
        .native_with_mod_block_entity(pos, |e| machine::get::<Node>(&e.nbt, KEY))
        .flatten()
    else {
        return;
    };
    game.set_block(pos, BLOCK);
    game.native_with_mod_block_entity(pos, |e| machine::put(&mut e.nbt, KEY, &node));
    cancel(event);
    game.sync(pos);
}

fn build_jar(
    host: &mut dyn ServerHost,
    player: u128,
    pos: [i32; 3],
    event: &mut RightClickBlockEvent<'_>,
) {
    if !knowledge::knows(player, JAR_RESEARCH) || crate::wand::held(host, player).is_none() {
        return;
    }
    let Some((c, node)) = Game::new(host).and_then(|mut game| {
        let c = jar_find(&game, pos)?;
        let node = game
            .native_with_mod_block_entity(c, |e| machine::get::<Node>(&e.nbt, KEY))
            .flatten()?;
        Some((c, node))
    }) else {
        return;
    };
    let mut cost = AspectList::new();
    for tag in PRIMALS {
        cost.add(tag, 70);
    }
    if !crate::wand::pay_whole(host, player, &cost) {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut node = node;
    let mut dice = seed(c, game.game_time());
    if dice.below(100) < JAR_STEP_PERCENT {
        node.modifier = jar_step(node.modifier);
    }
    game.set_block(c, JAR);
    game.native_with_mod_block_entity(c, |e| machine::put(&mut e.nbt, KEY, &node));
    for dy in -1..=2 {
        for dx in -1..=1 {
            for dz in -1..=1 {
                if (dx, dy, dz) != (0, 0, 0) {
                    game.set_block(jar_at(c, dx, dy, dz), AIR);
                }
            }
        }
    }
    cancel(event);
    game.sync(c);
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    if event.click.hand != Hand::Main {
        return;
    }
    let (pos, player) = (event.click.pos, event.click.player);
    let Some(block) = Game::new(host).map(|game| game.native_block(pos)) else {
        return;
    };
    if block == JAR {
        free_jar(host, player, pos, event);
    } else if glass(&block) {
        build_jar(host, player, pos, event);
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) -> bool {
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.native_block(pos) != JAR {
        return false;
    }
    let node = game
        .native_with_mod_block_entity(pos, |e| machine::get::<Node>(&e.nbt, KEY))
        .flatten();
    let creative = take_creative(pos);
    game.set_block(pos, AIR);
    if creative {
        return true;
    }
    let Some(key) = game.key(JAR) else {
        return true;
    };
    let Some(mut item) = ItemStack::new(key, 1) else {
        return true;
    };
    if let Some(node) = node {
        stack::write(&mut item, JAR_DATA, &node);
    }
    let out = game.stack(&item);
    game.pop_resource(pos, out);
    true
}

pub struct JarItem;

#[mod_api::horizon_part]
impl ItemPart for JarItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(node) = stack::read::<Node>(event.stack, JAR_DATA) else {
            return;
        };
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != JAR {
            return;
        }
        game.native_with_mod_block_entity(pos, |e| machine::put(&mut e.nbt, KEY, &node));
    }
}

pub fn register(r: &mut dyn Registrar) {
    crate::node_gen::register(r);
    let entity = r
        .block_entity_type("aura_node")
        .blocks(&[
            "aura_node",
            "silverwood_knot",
            "energized_aura_node",
            "node_in_a_jar",
        ])
        .build();
    if let Err(error) = r.block_entity_part(&entity, NodePart) {
        log::error!("{BLOCK}: {error:?}");
    }
    let jar = r.item_key("thaumrust_4:node_in_a_jar");
    r.item_part(jar, JarItem);
}
