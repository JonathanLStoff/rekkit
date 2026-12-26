//! The nova catalyst and nova cataclysm: a lit block becomes a primed TNT that looks like it, and its
//! explosion is `ExplosionNova`, which breaks blocks and pushes entities. Its fuse and its kind are the
//! TNT's own NBT, so a save keeps them.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::sync::Mutex;

use super::kit;
use mod_api::*;
use rekkit_hooks::{Game, Stack};

const TNT: &str = "minecraft:tnt";
const AIR: &str = "minecraft:air";
/// The block `pb.ar.bO` the tile looks for beside it.
const FIRE: &str = "minecraft:fire";
const FLINT: &str = "minecraft:flint_and_steel";
const CATALYST: &str = "equivalent_rust_2:nova_catalyst";
const CATACLYSM: &str = "equivalent_rust_2:nova_cataclysm";
/// The `ExplosionNova` size of each block, and the fuse of its primed entity.
struct Kind {
    block: &'static str,
    fuse: i16,
    size: f64,
}

const KINDS: [Kind; 2] = [
    Kind {
        block: CATALYST,
        fuse: 120,
        size: 8.0,
    },
    Kind {
        block: CATACLYSM,
        fuse: 160,
        size: 16.0,
    },
];

/// The 64 slots of the loot a blast leaves.
const SLOTS: usize = 64;
/// The step of a ray, and what it loses per step on top of the blocks it passes.
const STEP: f64 = 0.6;
/// The damage type of a blast.
const EXPLOSION: &str = "minecraft:explosion";

/// How a block's resistance slows a ray.
#[derive(Clone, Copy)]
pub(super) enum Resist {
    /// `ExplosionNova`: every block takes `(r + 0.3) * step`; a ray that runs out in a block under 30 still breaks it.
    Nova,
    /// `Combustion`: only a block over 12 takes `r * step`; a ray breaks a block only while it has strength left.
    Combustion,
}

impl Resist {
    /// What a block of resistance `r` (None for air) takes from a ray.
    fn loss(self, r: Option<f64>, step: f64) -> f64 {
        match (self, r) {
            (_, None) => 0.0,
            (Self::Nova, Some(r)) => (r + 0.3) * step,
            // Combustion.java:56 compares `pb.m[i].a(exploder)`, getExplosionResistance, which is the modern value: no scale.
            (Self::Combustion, Some(r)) if r > 12.0 => r * step,
            (Self::Combustion, Some(_)) => 0.0,
        }
    }

    /// Whether a ray that ran out inside a block still breaks it.
    fn spent_breaks(self, r: Option<f64>) -> bool {
        match self {
            Self::Nova => r.unwrap_or(0.0) < 30.0,
            Self::Combustion => false,
        }
    }
}

/// What a blast's rays, push and sound do: `ExplosionNova` and `Combustion` differ only in these.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    /// The ray's step; a ray also loses `step * 0.75` of its strength per step.
    pub step: f64,
    /// A ray starts at `size * (0.7 + spread * random)`.
    pub spread: f64,
    pub resist: Resist,
    /// The push reaches `size * push`.
    pub push: f64,
    /// Whether the push also damages what it reaches.
    pub hurt: bool,
    /// Lights the primed blocks it meets (an explosion's chain); otherwise they break like any block.
    pub chain: bool,
    /// Plays `kinesis` at a random pitch instead of the explosion sound.
    pub kinesis: bool,
}

/// `ExplosionNova`, the catalyst and cataclysm's blast.
pub(super) const NOVA: Shape = Shape {
    step: STEP,
    spread: 0.8,
    resist: Resist::Nova,
    push: 1.7,
    hurt: false,
    chain: true,
    kinesis: false,
};

/// `Combustion` (ee/Combustion.java), the hyperkinetic lens's blast.
pub(super) const COMBUSTION: Shape = Shape {
    step: 0.3,
    spread: 0.6,
    resist: Resist::Combustion,
    push: 2.0,
    hurt: true,
    chain: false,
    kinesis: true,
};

/// Blocks beside which something changed; only a tick may light them.
static CHECK: Mutex<Vec<(LevelDimension, [i32; 3])>> = Mutex::new(Vec::new());

fn kind(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.block == id)
}

pub fn register(r: &mut dyn Registrar) {
    for kind in &KINDS {
        let block = r.block_key(kind.block);
        r.block_part(block, Primer);
    }
}

/// Once a level tick: lights the blocks that got power or fire beside them.
pub fn tick(host: &mut dyn ServerHost, _event: &mut LevelTickPostEvent) {
    let waiting = CHECK.lock().map(|mut check| std::mem::take(&mut *check));
    for (dimension, pos) in waiting.unwrap_or_default() {
        let Some(level) = host.level(dimension.key().id()) else {
            continue;
        };
        let mut game = Game::at(host, level);
        let around = |d: [i32; 3]| std::array::from_fn::<i32, 3, _>(|i| pos[i] + d[i]);
        let fire = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ]
        .into_iter()
        .any(|d| game.native_block(around(d)) == FIRE);
        if fire || game.native_neighbor_signal(pos) > 0 {
            light(&mut game, pos, None);
        }
    }
}

pub fn stopped() {}

/// The flint and steel's left click on the block lights it (`onBlockClicked`); it costs no durability there.
pub fn left_click(host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) {
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(held) = living.equipment(&*host, EquipmentSlot::MainHand) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.item_id(held.item()) != FLINT || kind(&game.native_block(event.pos)).is_none() {
        return;
    }
    light(&mut game, event.pos, None);
}

/// A primed block's tick: the mod's own blast when the fuse ends. The game's explosion does not say
/// which entity it comes from, and the entity is gone when it is told, so it never gets that far.
pub fn burn(host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) {
    if event.kind != TNT {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let tags = entity.tags(&*host).unwrap_or_default();
    let Some(kind) = tags.iter().find_map(|tag| kind(tag)) else {
        return;
    };
    let nbt = entity.nbt(host);
    let ends = nbt
        .is_some_and(|nbt| matches!(nbt.get(&"fuse".into()), Some(Tag::Short(fuse)) if *fuse <= 1));
    if !ends {
        return;
    }
    let Some(at) = entity.position(&*host) else {
        return;
    };
    event.cancelled = true;
    entity.discard(host);
    let allowed = host.game_rule("minecraft:tnt_explodes");
    if matches!(allowed, Ok(GameRuleValue::Bool(false))) {
        return;
    }
    if let Some(mut game) = Game::new(host) {
        // `EntityNovaPrimed`'s place is its middle, half its height up.
        blast(&mut game, [at[0], at[1] + 0.5, at[2]], kind.size, NOVA);
    }
}

fn check(dimension: LevelDimension, pos: BlockPos) {
    if let Ok(mut check) = CHECK.lock() {
        check.push((dimension, [pos.x, pos.y, pos.z]));
    }
}

/// `lightFuse`: the block goes and a primed TNT that looks like it takes its place. `None` rolls the
/// original's fuse, `Some(0)` is the chain of an explosion.
fn light(game: &mut Game, pos: [i32; 3], fuse: Option<i16>) {
    let id = game.native_block(pos);
    let Some(kind) = kind(&id) else {
        return;
    };
    let fuse = match fuse {
        Some(fuse) => fuse,
        None => {
            let half = u32::try_from(kind.fuse / 2).unwrap_or(1);
            kind.fuse / 4 + i16::try_from(kit::roll(game, half)).unwrap_or(0)
        }
    };
    game.set_block(pos, AIR);
    let at = pos.map(|c| f64::from(c) + 0.5);
    // shortcut: every primed block gets the player's hop; the original gives none to a block with no placer.
    let turn = f64::from(kit::roll(game, 1 << 24)) / f64::from(1u32 << 24) * TAU;
    let hop = [
        -turn.to_radians().sin() * 0.02,
        0.2,
        -turn.to_radians().cos() * 0.02,
    ];
    summon(game, kind.block, at, hop, fuse);
}

/// A primed TNT that looks like `block`, and carries its name as a tag.
fn summon(game: &mut Game, block: &str, at: [f64; 3], motion: [f64; 3], fuse: i16) {
    let list = |values: [f64; 3]| Tag::List(values.map(|v| Tag::Double(v.to_bits())).into());
    let mut state = Compound::default();
    state.insert("Name".into(), Tag::String(block.into()));
    let mut nbt = Compound::default();
    nbt.insert("block_state".into(), Tag::Compound(state));
    nbt.insert("fuse".into(), Tag::Short(fuse));
    nbt.insert("Motion".into(), list(motion));
    nbt.insert("Tags".into(), Tag::List(vec![Tag::String(block.into())]));
    let dimension = game.host.dimension();
    game.host.summon(dimension, TNT, at, nbt);
}

struct Primer;

#[mod_api::horizon_part]
impl BlockPart for Primer {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        check(event.dimension, event.pos);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        check(event.dimension, event.pos);
        Flow::Continue
    }

    /// Lit by the explosion instead (`quantityDropped` is 0 there).
    fn can_drop_from_explosion(
        &self,
        _: &dyn LevelHost,
        _: &mut CanDropFromExplosionEvent<'_>,
    ) -> Option<bool> {
        Some(false)
    }

    /// A block an explosion breaks goes off at once (`onBlockDestroyedByExplosion`).
    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        if let Some(mut game) = Game::new(host) {
            light(&mut game, [event.pos.x, event.pos.y, event.pos.z], Some(0));
        }
    }
}

/// `doExplosionA` (the rays and the push), then `doExplosionB` (the sound, the blocks, their drops and
/// the loot), for the blast `shape` of `size`.
pub(super) fn blast(game: &mut Game, center: [f64; 3], size: f64, shape: Shape) {
    let cells = rays(game, center, size, shape);
    push(game, center, size * shape.push, shape.hurt);
    if shape.kinesis {
        let pitch = (1.0 + (random(game) - random(game)) * 0.2) * 0.7;
        kit::sound(game, center, "kinesis", 4.0, pitch as f32);
    } else {
        game.play_sound("minecraft:entity.generic.explode", center, 4.0, 0.7);
    }
    let mut pile: Vec<Option<Stack>> = vec![None; SLOTS];
    for pos in cells.into_iter().rev() {
        let id = game.native_block(pos);
        if id == AIR {
            continue;
        }
        if shape.chain && kind(&id).is_some() {
            light(game, pos, Some(0));
            continue;
        }
        let drops = game.block_drops(pos);
        gather(game, &mut pile, drops);
        game.set_block(pos, AIR);
    }
    eject(game, center.map(|c| c.floor() as i32), pile);
}

/// The cells of the cube's faces each ray reaches, each once, in the order the rays find them.
fn rays(game: &mut Game, center: [f64; 3], size: f64, shape: Shape) -> Vec<[i32; 3]> {
    const SIDE: i32 = 16;
    let mut order = Vec::new();
    let mut seen = HashSet::new();
    let mut resist: HashMap<[i32; 3], Option<f64>> = HashMap::new();
    for j in 0..SIDE {
        for l in 0..SIDE {
            for k in 0..SIDE {
                let on_face = [j, l, k].iter().any(|&c| c == 0 || c == SIDE - 1);
                if !on_face {
                    continue;
                }
                let unit = [j, l, k].map(|c| f64::from(c) / f64::from(SIDE - 1) * 2.0 - 1.0);
                let len = unit.iter().map(|v| v * v).sum::<f64>().sqrt();
                let dir = unit.map(|v| v / len);
                let mut strength = size * (0.7 + shape.spread * random(game));
                let mut at = center;
                while strength > 0.0 {
                    let cell = at.map(|c| c.floor() as i32);
                    let r = *resist.entry(cell).or_insert_with(|| resistance(game, cell));
                    strength -= shape.resist.loss(r, shape.step);
                    if (strength > 0.0 || shape.resist.spent_breaks(r)) && seen.insert(cell) {
                        order.push(cell);
                    }
                    at = std::array::from_fn(|i| at[i] + dir[i] * shape.step);
                    strength -= shape.step * 0.75;
                }
            }
        }
    }
    order
}

/// A random number from 0 up to, not including, 1.
fn random(game: &mut Game) -> f64 {
    const STEPS: u32 = 1 << 24;
    f64::from(kit::roll(game, STEPS)) / f64::from(STEPS)
}

/// What a block takes from a ray; None for air, which takes nothing.
fn resistance(game: &Game, pos: [i32; 3]) -> Option<f64> {
    let host = &*game.host;
    let state = game.level.block_state(host, pos)?;
    if state.block().id(host).ends_with("air") {
        return None;
    }
    host.block_states()
        .explosion_resistance(state)
        .map(f64::from)
}

/// `doExplosionA`'s knockback: an entity within reach is pushed away from the centre, by how near
/// it is; `hurt` also damages it by the same measure (`Combustion`). The original scales this by the
/// blocks between (not ported), so here it is full strength.
fn push(game: &mut Game, center: [f64; 3], reach: f64, hurt: bool) {
    let near = game.level.entities_in(
        game.host,
        center.map(|c| c - reach - 1.0),
        center.map(|c| c + reach + 1.0),
    );
    for entity in near.unwrap_or_default() {
        let Some(at) = entity.position(game.host) else {
            continue;
        };
        let delta: [f64; 3] = std::array::from_fn(|i| at[i] - center[i]);
        let dist = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
        if dist == 0.0 || dist / reach > 1.0 {
            continue;
        }
        let push = 1.0 - dist / reach;
        if hurt {
            let damage = (push * push + push) / 2.0 * 8.0 * reach + 1.0;
            let _ = entity.hurt(game.host, EXPLOSION, damage.floor() as f32, None, None);
        }
        let Some(motion) = entity.velocity(game.host) else {
            continue;
        };
        entity.set_velocity(
            game.host,
            std::array::from_fn(|i| motion[i] + delta[i] / dist * push),
        );
    }
}

/// `doExplosionB`'s 64 slots: a drop fills the first empty slot whole, or tops up the same item in a
/// slot to its stack size, and what is left goes on.
pub(super) fn gather(game: &mut Game, slots: &mut [Option<Stack>], drops: Vec<Stack>) {
    for mut drop in drops {
        if drop.count == 0 {
            continue;
        }
        let max = game
            .engine(&drop)
            .and_then(|item| game.host.max_stack_size(item.item()))
            .unwrap_or(64);
        for slot in slots.iter_mut() {
            if drop.count == 0 {
                break;
            }
            match slot {
                None => {
                    *slot = Some(drop.clone());
                    drop.count = 0;
                }
                Some(pile) if same_item(pile, &drop) && pile.count < max => {
                    let moved = (max - pile.count).min(drop.count);
                    pile.count += moved;
                    drop.count -= moved;
                }
                Some(_) => {}
            }
        }
    }
}

fn same_item(a: &Stack, b: &Stack) -> bool {
    a.item == b.item && a.damage == b.damage && a.extra == b.extra
}

/// `ejectDropList`: the pile falls at `pos`.
pub(super) fn eject(game: &mut Game, pos: [i32; 3], pile: Vec<Option<Stack>>) {
    for stack in pile.into_iter().flatten() {
        game.pop_resource(pos, stack);
    }
}
