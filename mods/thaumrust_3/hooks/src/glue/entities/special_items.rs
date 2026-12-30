//! Glue for the two entities that hold a stack: the magic item, which hangs where it is, and the following
//! item, which flies to an entity or a point.
//!
//! Both are thrown types on the snowball template (`horizon/entity_type/magic_item.json` and
//! `following_item.json`): the engine cannot move a general entity, nor keep the saved keys of these two. The
//! template only carries them. Before each of its ticks this file works out the original's move, blocks and
//! all, and gives the engine the velocity that makes it.
//!
//! The original counts an item's place from the middle of its box, the engine from the bottom. The spawn
//! functions take the original's.

use super::projectiles::around;
use crate::glue::client::particle_block;
use crate::glue::client::particle_light::{self, SPARKLE_SIZE};
use crate::glue::client::ray_texture::RayTexture;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use tc::items::special_item::blast_damage;

pub const MAGIC_ITEM: &str = "thaumrust_3:magic_item";
pub const FOLLOWING_ITEM: &str = "thaumrust_3:following_item";

/// The width and height of the box, and from its bottom to its middle.
const SIZE: f64 = 0.25;
const HALF: f64 = SIZE / 2.0;
const AIR_DRAG: f64 = 0.875;
const GROUND_DRAG: f64 = 0.98;
/// The slipperiness of most blocks.
const FRICTION: f64 = 0.6;
/// How near a following item lets go of its target.
const ARRIVED: f64 = 0.5;
/// How much further than a player's own box a player picks up, to each side.
const REACH: f64 = 1.0;
/// The slots of a player that take items.
const SLOTS: u32 = 36;
const LAVA_DAMAGE: i32 = 4;
const FIRE_DAMAGE: i32 = 1;
/// How far into a cell a box must reach to touch the block there.
const SKIN: f64 = 0.001;
/// The type of following item that trails bubbles instead of sparkles.
const BUBBLES: i16 = 10;
const BUBBLE_COLOR: [f32; 3] = [0.33, 0.33, 1.0];
/// The trail of an item that flies nowhere.
const NO_TRAIL: i16 = -1;

/// What the engine does to a thrown entity without gravity before it moves it.
const ENGINE_DRAG: f64 = 0.99;
const ENGINE_WATER_DRAG: f64 = 0.8;
/// How far the engine may leave it from its own place before it is put back.
const ASTRAY: f64 = 1.0e-3;
const TOUCH: f64 = 1.0e-7;

#[derive(Clone, Debug, PartialEq)]
struct Held {
    /// The stack as it is saved.
    item: Compound,
    health: i32,
    /// Ticks it still burns.
    alight: i32,
    age: i32,
    lifespan: i32,
    gravity: f64,
    /// The sparkle of a following item.
    kind: i16,
    velocity: [f64; 3],

    // Not saved, as in the original: loaded again, a following item has no target and falls.
    /// The entity it follows, by its id.
    follows: Option<u32>,
    goal: Option<[f64; 3]>,
    /// It passes through blocks.
    through: bool,
    /// Counts from 20 to 1; it flies 1/20 of a block a tick, up to 1.
    haste: i32,
    /// Where its last step ends, by the bottom of its box: the engine stops a thrown entity at a creature.
    at: [f64; 3],
    /// Not ticked yet since it was made or loaded.
    fresh: bool,
}

impl Default for Held {
    fn default() -> Self {
        Self {
            item: Compound::default(),
            health: 5,
            alight: 0,
            age: 0,
            lifespan: 6000,
            gravity: 0.04,
            kind: 3,
            velocity: [0.0; 3],
            follows: None,
            goal: None,
            through: false,
            haste: 20,
            at: [0.0; 3],
            fresh: true,
        }
    }
}

static HELD: AttachmentType<Held> = AttachmentType {
    namespace: "thaumrust_3",
    name: "special_item",
    default: Held::default,
    codec: Some(AttachmentCodec {
        encode: |held| Ok(held.save()),
        decode: |nbt| Ok(Held::load(nbt)),
    }),
    copy_on_death: false,
    sync: false,
};

/// The stack, for the renderer.
static SHOWN: AttachmentType<Compound> = AttachmentType {
    namespace: "thaumrust_3",
    name: "special_item_shown",
    default: Compound::default,
    codec: Some(AttachmentCodec {
        encode: |item| Ok(item.clone()),
        decode: |nbt| Ok(nbt.clone()),
    }),
    copy_on_death: false,
    sync: true,
};

/// The type of a following item while it flies to its goal, for the client's trail.
static TRAIL: AttachmentType<i16> = AttachmentType {
    namespace: "thaumrust_3",
    name: "special_item_trail",
    default: || NO_TRAIL,
    codec: Some(AttachmentCodec {
        encode: |kind| Ok([("type".into(), Tag::Short(*kind))].into()),
        decode: |nbt| Ok(number(nbt.get(&"type".into())).map_or(NO_TRAIL, |kind| kind as i16)),
    }),
    copy_on_death: false,
    sync: true,
};

fn number(tag: Option<&Tag>) -> Option<f64> {
    match tag? {
        Tag::Byte(n) => Some(f64::from(*n)),
        Tag::Short(n) => Some(f64::from(*n)),
        Tag::Int(n) => Some(f64::from(*n)),
        Tag::Long(n) => Some(*n as f64),
        Tag::Float(bits) => Some(f64::from(f32::from_bits(*bits))),
        Tag::Double(bits) => Some(f64::from_bits(*bits)),
        _ => None,
    }
}

impl Held {
    /// The original's own keys, and the velocity.
    fn save(&self) -> Compound {
        let mut nbt = Compound::default();
        nbt.insert("Item".into(), Tag::Compound(self.item.clone()));
        nbt.insert("Health".into(), Tag::Short(self.health as i16));
        nbt.insert("Fire".into(), Tag::Short(self.alight as i16));
        nbt.insert("Age".into(), Tag::Int(self.age));
        nbt.insert("Lifespan".into(), Tag::Int(self.lifespan));
        nbt.insert("gravity".into(), Tag::Double(self.gravity.to_bits()));
        nbt.insert("type".into(), Tag::Short(self.kind));
        for (key, v) in ["vx", "vy", "vz"].into_iter().zip(self.velocity) {
            nbt.insert(key.into(), Tag::Double(v.to_bits()));
        }
        nbt
    }

    /// From its own data, or from the keys of a summoned entity. What is missing is as in a new one.
    fn load(nbt: &Compound) -> Self {
        let new = Self::default();
        let read = |key: &str| number(nbt.get(&key.into()));
        let int = |key: &str, or: i32| read(key).map_or(or, |n| n as i32);
        Self {
            item: match nbt.get(&"Item".into()) {
                Some(Tag::Compound(item)) => item.clone(),
                _ => Compound::default(),
            },
            health: int("Health", new.health) & 255,
            alight: int("Fire", new.alight).max(0),
            age: int("Age", new.age),
            lifespan: int("Lifespan", new.lifespan),
            gravity: read("gravity").unwrap_or(new.gravity),
            kind: int("type", new.kind.into()) as i16,
            velocity: ["vx", "vy", "vz"].map(|key| read(key).unwrap_or(0.0)),
            ..new
        }
    }

    /// `EntityFollowingItem#j_`, for one whose middle is at `middle`. True while it flies to its goal.
    fn steer(&mut self, middle: [f64; 3]) -> bool {
        let Some(goal) = self.goal else {
            self.velocity[1] -= self.gravity;
            return false;
        };
        self.haste = (self.haste - 1).max(1);
        let way: [f64; 3] = std::array::from_fn(|i| goal[i] - middle[i]);
        let far = way.iter().map(|c| c * c).sum::<f64>().sqrt();
        if far > ARRIVED {
            self.velocity = way.map(|c| c / (far * f64::from(self.haste)));
        } else {
            self.velocity = self.velocity.map(|c| c * 0.1);
            self.goal = None;
            self.follows = None;
            self.through = false;
        }
        true
    }

    /// Gravity takes from a rise only: at rest it hangs.
    fn weigh(&mut self) {
        if self.velocity[1] > 0.0 {
            self.velocity[1] -= self.gravity;
        }
        if self.gravity == 0.0 && self.velocity[1] < 0.01 {
            self.velocity[1] = 0.0;
        }
    }

    /// The step it makes among `blocks`. What it meets stops it on that axis. The answer's second part is
    /// whether it lies on ground.
    fn go(&mut self, blocks: &[[f64; 6]]) -> ([f64; 3], bool) {
        if self.through {
            return (self.velocity, false);
        }
        let wanted = self.velocity;
        let step = sweep(self.at, wanted, blocks);
        for i in 0..3 {
            if step[i] != wanted[i] {
                self.velocity[i] = 0.0;
            }
        }
        (step, wanted[1] < 0.0 && step[1] != wanted[1])
    }

    /// Drag, after a step. `friction` is that of the ground it lies on.
    fn slow(&mut self, friction: Option<f64>) {
        let drag = friction.map_or(AIR_DRAG, |friction| friction * GROUND_DRAG);
        self.velocity = self.velocity.map(|c| c * drag);
        if friction.is_some() {
            self.velocity[1] *= -0.5;
        }
    }

    /// What burning on takes this tick, in `block`: 1 each second, for 8 seconds after fire and 15 after lava.
    /// `wet`, in water or rain, puts it out, and fire does not light it.
    fn smoulder(&mut self, block: &str, wet: bool) -> i32 {
        let damage = i32::from(self.alight > 0 && self.alight % 20 == 0);
        let left = (self.alight - 1).max(0);
        self.alight = match burns(block) {
            LAVA_DAMAGE => 300,
            _ if wet => 0,
            FIRE_DAMAGE => left.max(160),
            _ => left,
        };
        damage
    }

    /// False if `damage` ends it.
    fn survives(&mut self, damage: i32) -> bool {
        self.health -= damage;
        self.health > 0
    }

    /// A tick older. False at the end of its life.
    fn lives_on(&mut self, damage: i32) -> bool {
        self.age += 1;
        self.health -= damage;
        self.age < self.lifespan && (damage == 0 || self.health > 0)
    }
}

// The rules, without the game.

fn box_at([x, y, z]: [f64; 3]) -> [f64; 6] {
    [x - HALF, y, z - HALF, x + HALF, y + SIZE, z + HALF]
}

fn middle([x, y, z]: [f64; 3]) -> [f64; 3] {
    [x, y + HALF, z]
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// How far the box at `at` gets on a step of `v` past `blocks`: up or down first, then x, then z.
fn sweep(at: [f64; 3], v: [f64; 3], blocks: &[[f64; 6]]) -> [f64; 3] {
    let mut own = box_at(at);
    let mut step = v;
    for axis in [1, 0, 2] {
        let beside = |b: &&[f64; 6]| {
            (0..3).all(|i| i == axis || b[i] < own[i + 3] - TOUCH && b[i + 3] > own[i] + TOUCH)
        };
        let mut far = v[axis];
        for block in blocks.iter().filter(beside) {
            if far > 0.0 && block[axis] >= own[axis + 3] - TOUCH {
                far = far.min((block[axis] - own[axis + 3]).max(0.0));
            } else if far < 0.0 && block[axis + 3] <= own[axis] + TOUCH {
                far = far.max((block[axis + 3] - own[axis]).min(0.0));
            }
        }
        own[axis] += far;
        own[axis + 3] += far;
        step[axis] = far;
    }
    step
}

/// The cells that can stop a step of `v`. A fence reaches out of its cell, so the row under counts too.
fn cells(at: [f64; 3], v: [f64; 3]) -> Vec<[i32; 3]> {
    let own = box_at(at);
    let low = cell(std::array::from_fn(|i| own[i] + v[i].min(0.0)));
    let high = cell(std::array::from_fn(|i| own[i + 3] + v[i].max(0.0)));
    let mut found = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1] - 1..=high[1] {
            found.extend((low[2]..=high[2]).map(|z| [x, y, z]));
        }
    }
    found
}

/// The way out of the full block that `at` is in: the axis and the sign of the nearest side that is open.
/// `open` tells it of west, east, down, up, north and south.
fn way_out(at: [f64; 3], open: [bool; 6]) -> Option<(usize, f64)> {
    let mut best: Option<(f64, usize, f64)> = None;
    for (side, _) in open.iter().enumerate().filter(|(_, open)| **open) {
        let axis = side / 2;
        let within = at[axis] - at[axis].floor();
        let (far, sign) = if side % 2 == 0 {
            (within, -1.0)
        } else {
            (1.0 - within, 1.0)
        };
        if best.is_none_or(|(nearest, ..)| far < nearest) {
            best = Some((far, axis, sign));
        }
    }
    best.map(|(_, axis, sign)| (axis, sign))
}

/// How many of `count` go into a player's slots. `held` is the full or part-full ones: whether each has the
/// same item, and how many of it.
fn fits(held: &[(bool, u32)], most: u32, count: u32) -> u32 {
    let beside = held.iter().filter(|(alike, _)| *alike);
    let beside: u32 = beside.map(|(_, there)| most.saturating_sub(*there)).sum();
    let empty = SLOTS.saturating_sub(held.len() as u32);
    count.min(beside + empty * most)
}

/// Whether a player whose box is `player` touches the item at `at`.
fn in_reach([low, high]: [[f64; 3]; 2], at: [f64; 3]) -> bool {
    let own = box_at(at);
    let reach = [REACH, 0.0, REACH];
    (0..3).all(|i| own[i] < high[i] + reach[i] && own[i + 3] > low[i] - reach[i])
}

/// What a block does to an item in it.
fn burns(block: &str) -> i32 {
    match block {
        "minecraft:lava" => LAVA_DAMAGE,
        "minecraft:fire" | "minecraft:soul_fire" => FIRE_DAMAGE,
        _ => 0,
    }
}

/// The cells its box at `at` is in, less a hair, as the game looks for blocks that hurt what touches them.
fn touched(at: [f64; 3]) -> Vec<[i32; 3]> {
    let own = box_at(at);
    let low = cell(std::array::from_fn(|i| own[i] + SKIN));
    let high = cell(std::array::from_fn(|i| own[i + 3] - SKIN));
    let mut found = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            found.extend((low[2]..=high[2]).map(|z| [x, y, z]));
        }
    }
    found
}

/// The velocity to give the engine so that, its own drag applied, the entity moves by `step`.
fn for_engine(step: [f64; 3], wet: bool) -> [f64; 3] {
    let drag = if wet { ENGINE_WATER_DRAG } else { ENGINE_DRAG };
    step.map(|c| c / drag)
}

// Spawning. `at` is the middle of the item, as the original counts.

/// A magic item that rises slowly out of the crucible (`TileCrucible#ejectItem`). The `first` stack goes straight
/// up, the others drift a little.
pub fn spawn_rising_magic_item(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    stack: &ItemStack,
    first: bool,
) -> Option<EntityRef> {
    let drift = if first {
        [0.0; 2]
    } else {
        let [a, b, c, d]: [f32; 4] = draws(host, level);
        [a - b, c - d].map(|way| f64::from(way) * 0.01)
    };
    spawn(host, level, MAGIC_ITEM, at, stack, rising(drift))
}

fn rising([east, south]: [f64; 2]) -> Held {
    Held {
        velocity: [east, 0.1, south],
        gravity: 0.0,
        ..Held::default()
    }
}

/// A magic item that hangs where it is made, as a wand's Thaumonomicon.
pub fn spawn_still_magic_item(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    stack: &ItemStack,
) -> Option<EntityRef> {
    let held = Held {
        gravity: 0.0,
        ..Held::default()
    };
    spawn(host, level, MAGIC_ITEM, at, stack, held)
}

/// An item that follows `target` through blocks, as the elemental axe and shovel make it. `kind` is its sparkle, 10 for bubbles.
pub fn spawn_following_item(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    stack: &ItemStack,
    target: EntityRef,
    kind: i16,
) -> Option<EntityRef> {
    let held = Held {
        kind,
        follows: Some(target.id()),
        goal: middle_of(&*host, target),
        through: true,
        ..Held::default()
    };
    spawn(host, level, FOLLOWING_ITEM, at, stack, held)
}

fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: &str,
    [x, y, z]: [f64; 3],
    stack: &ItemStack,
    mut held: Held,
) -> Option<EntityRef> {
    held.item = stack.to_saved_nbt(&*host)?;
    let dimension = level.dimension().id(&*host)?;
    let id = host.summon(&dimension, kind, [x, y - HALF, z], held.save())?;
    let entity = host.entity(id)?;
    if let Err(error) = HELD.set(host, Holder::Entity(id), held) {
        log::error!("a new {kind} has no state: {error:?}");
        entity.discard(host);
        return None;
    }
    Some(entity)
}

// For those who take one, as the golems do.

/// The stack a magic or following item holds. None for any other entity, and for one not ticked yet.
pub fn stack(host: &mut dyn ServerHost, entity: EntityRef) -> Option<ItemStack> {
    let held = HELD.get_existing(host, Holder::Entity(entity.id()));
    ItemStack::from_saved_nbt(&*host, &held.ok().flatten()?.item)
}

/// Changes the stack a magic or following item holds. False if it holds none, or cannot keep it.
pub fn set_stack(host: &mut dyn ServerHost, entity: EntityRef, stack: &ItemStack) -> bool {
    let holder = Holder::Entity(entity.id());
    let Some(mut held) = HELD.get_existing(host, holder).ok().flatten() else {
        return false;
    };
    let Some(item) = stack.to_saved_nbt(&*host) else {
        return false;
    };
    held.item = item.clone();
    if let Err(error) = HELD.set(host, holder, held) {
        log::error!("a special item cannot keep its stack: {error:?}");
        return false;
    }
    show(host, holder, &item);
    true
}

// In the game.

/// `N` draws from 0 to 1.
fn draws<const N: usize>(host: &mut dyn ServerHost, level: LevelRef) -> [f32; N] {
    let drawn = level.with_random(host, |random| [(); N].map(|()| random.next_float()));
    drawn.unwrap_or([0.5; N])
}

fn middle_of(host: &dyn ServerHost, entity: EntityRef) -> Option<[f64; 3]> {
    let [x, _, z] = entity.position(host)?;
    let [low, high] = entity.bounding_box(host)?;
    Some([x, (low[1] + high[1]) / 2.0, z])
}

/// The collision boxes of the block at `pos`, in the block.
fn shape(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Vec<[f64; 6]> {
    let state = level.block_state(host, pos);
    let shape =
        state.and_then(|state| level.block_shape(host, state, pos, BlockShapeKind::Collision));
    shape.unwrap_or_default()
}

fn boxes(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], v: [f64; 3]) -> Vec<[f64; 6]> {
    let mut found = Vec::new();
    for pos in cells(at, v) {
        let corner = pos.map(f64::from);
        let placed = |b: [f64; 6]| std::array::from_fn(|i| b[i] + corner[i % 3]);
        found.extend(shape(host, level, pos).into_iter().map(placed));
    }
    found
}

fn is_full(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    shape(host, level, pos) == [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
}

/// The points of a box that a blast must see, as the original's game picks them: from its low corner, each
/// 1 / (2 x its side + 1) of the box further.
fn seen_points([low, high]: [[f64; 3]; 2]) -> Vec<[f64; 3]> {
    let along = |i: usize| {
        let side = high[i] - low[i];
        let steps = side * 2.0 + 1.0;
        (0..=steps as i32).map(move |n| low[i] + side * f64::from(n) / steps)
    };
    let mut points = Vec::new();
    for x in along(0) {
        for y in along(1) {
            points.extend(along(2).map(|z| [x, y, z]));
        }
    }
    points
}

/// The part of the box that no block hides from `center`, 0 to 1.
fn exposure(
    host: &dyn ServerHost,
    level: LevelRef,
    center: [f64; 3],
    bounds: [[f64; 3]; 2],
) -> f64 {
    let points = seen_points(bounds);
    let open = |point: &&[f64; 3]| {
        let hit = level.clip(host, center, **point, ClipBlock::Collider, ClipFluid::None);
        hit.is_none_or(|hit| hit.miss)
    };
    points.iter().filter(open).count() as f64 / points.len() as f64
}

/// `explosion_start`: a blast hurts the magic and following items in its reach, which the engine's own does not.
pub fn blasted(host: &mut dyn ServerHost, event: &ExplosionStartEvent<'_>) {
    let blast = event.explosion;
    // A wind burst only pushes.
    if blast.interaction == BlockInteraction::TriggerBlock {
        return;
    }
    let Some(level) = host.level(blast.dimension) else {
        return;
    };
    let power = f64::from(blast.radius);
    let low = blast.center.map(|c| c - power * 2.0);
    let high = blast.center.map(|c| c + power * 2.0);
    for entity in level.entities_in(&*host, low, high).unwrap_or_default() {
        let kind = entity.kind(&*host).map(|kind| kind.id(&*host));
        if !kind.is_some_and(|kind| kind == MAGIC_ITEM || kind == FOLLOWING_ITEM) {
            continue;
        }
        let holder = Holder::Entity(entity.id());
        let held = HELD.get_existing(host, holder).ok().flatten();
        let at = middle_of(&*host, entity);
        let bounds = entity.bounding_box(&*host);
        let (Some(mut held), Some(at), Some(bounds)) = (held, at, bounds) else {
            continue;
        };
        let away = (0..3).map(|i| (at[i] - blast.center[i]).powi(2));
        let away = away.sum::<f64>().sqrt();
        let seen = exposure(&*host, level, blast.center, bounds);
        let Some(damage) = blast_damage(away, power, seen) else {
            continue;
        };
        if !held.survives(damage) {
            entity.discard(host);
        } else if let Err(error) = HELD.set(host, holder, held) {
            log::error!("a special item does not feel a blast: {error:?}");
        }
    }
}

/// `projectile_impact`: they find their own way among blocks and pass through creatures, so the engine's hits
/// never count. True cancels the impact.
pub fn impact(event: &ProjectileImpactEvent<'_>) -> bool {
    event.kind == MAGIC_ITEM || event.kind == FOLLOWING_ITEM
}

/// `entity_tick_pre`. True cancels the engine's tick of the entity.
pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) -> bool {
    let following = event.kind == FOLLOWING_ITEM;
    if !following && event.kind != MAGIC_ITEM {
        return false;
    }
    let (Some(level), Some(entity)) = (host.level(event.dimension), host.entity(event.entity))
    else {
        return false;
    };
    let Some(real) = entity.position(&*host) else {
        return false;
    };
    let holder = Holder::Entity(entity.id());
    let known = HELD.get_existing(host, holder).ok().flatten();
    let known = known.or_else(|| summoned(host, entity));
    let Some((mut held, stack)) = known.and_then(|held| {
        let stack = ItemStack::from_saved_nbt(&*host, &held.item)?;
        Some((held, stack))
    }) else {
        // It holds nothing, or an item the game no longer has.
        entity.discard(host);
        return true;
    };
    if held.fresh {
        held.fresh = false;
        held.at = real;
        // The engine's gravity is not the original's, and a client would let it sink between two updates.
        entity.set_no_gravity(host, true);
        show(host, holder, &held.item);
    } else if (0..3).any(|i| (held.at[i] - real[i]).abs() > ASTRAY) {
        entity.teleport_to(host, held.at, None);
    }

    if following {
        let target = held.follows.and_then(|id| host.entity(id));
        if let Some(goal) = target.and_then(|target| middle_of(&*host, target)) {
            held.goal = Some(goal);
        }
        let flies = held.steer(middle(held.at));
        mark_trail(host, holder, if flies { held.kind } else { NO_TRAIL });
    }
    held.weigh();
    disturb(host, level, &mut held);

    let blocks = if held.through {
        Vec::new()
    } else {
        boxes(&*host, level, held.at, held.velocity)
    };
    let (step, on_ground) = held.go(&blocks);
    held.at = std::array::from_fn(|i| held.at[i] + step[i]);
    let friction = on_ground.then(|| ground_friction(&*host, level, held.at));
    held.slow(friction);

    let pos = cell(middle(held.at));
    let here = level.block(&*host, pos);
    let here = here.map(|block| block.id(&*host).to_string());
    let here = here.unwrap_or_default();
    let wet = here == "minecraft:water" || level.is_raining_at(&*host, pos) == Some(true);
    let mut damage = burns(&here) + held.smoulder(&here, wet);
    if !held.through {
        damage += pricks(&*host, level, held.at);
    }
    if !held.lives_on(damage) || !offer(host, level, holder, &mut held, stack) {
        entity.discard(host);
        return true;
    }
    let in_water = entity.is_in_water(&*host).unwrap_or(false);
    entity.set_velocity(host, for_engine(step, in_water));
    if let Err(error) = HELD.set(host, holder, held) {
        // Without it, it would start over each tick and could be picked up twice.
        log::error!("{} cannot keep its state: {error:?}", event.kind);
        entity.discard(host);
        return true;
    }
    false
}

/// What the cactuses it touches take from it this tick, one each.
fn pricks(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> i32 {
    let blocks = touched(at).into_iter();
    let blocks = blocks.filter_map(|pos| level.block(host, pos));
    blocks
        .filter(|block| block.id(host) == "minecraft:cactus")
        .count() as i32
}

/// The state of one that `/summon` made: the keys it was given.
fn summoned(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Held> {
    let nbt = entity.nbt(host)?;
    Some(Held {
        velocity: entity.velocity(&*host).unwrap_or_default(),
        ..Held::load(&nbt)
    })
}

fn show(host: &mut dyn ServerHost, holder: Holder, item: &Compound) {
    if let Err(error) = SHOWN.set(host, holder, item.clone()) {
        log::error!("a special item's stack is not shown: {error:?}");
    }
}

/// Lava throws it up; a full block it is in pushes it out.
fn disturb(host: &mut dyn ServerHost, level: LevelRef, held: &mut Held) {
    let at = middle(held.at);
    let pos = cell(at);
    let block = level.block(&*host, pos);
    if block.is_some_and(|block| block.id(&*host) == "minecraft:lava") {
        let d: [f32; 5] = draws(host, level);
        let spread = |a: f32, b: f32| f64::from(a - b) * 0.2;
        held.velocity = [spread(d[0], d[1]), 0.2, spread(d[2], d[3])];
        let pitch = 2.0 + d[4] * 0.4;
        let source = SoundSource::Neutral;
        level.play_sound(
            host,
            "minecraft:entity.generic.burn",
            at,
            source,
            0.4,
            pitch,
        );
    }
    if !is_full(&*host, level, pos) {
        return;
    }
    let open = std::array::from_fn(|side| {
        let mut next = pos;
        next[side / 2] += if side % 2 == 0 { -1 } else { 1 };
        !is_full(&*host, level, next)
    });
    if let Some((axis, sign)) = way_out(at, open) {
        let [draw] = draws(host, level);
        held.velocity[axis] = sign * (f64::from(draw) * 0.2 + 0.1);
    }
}

fn ground_friction(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> f64 {
    let [x, y, z] = cell(at);
    let state = level.block_state(host, [x, y - 1, z]);
    let friction = state.and_then(|state| host.block_states().friction(state));
    friction.map_or(FRICTION, f64::from)
}

/// Offers the stack to the players it touches. False when none of it is left.
fn offer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    holder: Holder,
    held: &mut Held,
    mut stack: ItemStack,
) -> bool {
    let players = level.online_players(&*host).unwrap_or_default();
    for player in players {
        let body = player.entity();
        let near = body.bounding_box(&*host);
        if !near.is_some_and(|near| in_reach(near, held.at))
            || body.is_alive(&*host) != Some(true)
            || player.is_spectator(&*host) != Some(false)
        {
            continue;
        }
        let taken = give(host, player, &stack);
        if taken == 0 {
            continue;
        }
        let Some(rest) = stack.shrink(taken) else {
            return false;
        };
        let Some(item) = rest.to_saved_nbt(&*host) else {
            return false;
        };
        held.item = item;
        show(host, holder, &held.item);
        stack = rest;
    }
    true
}

/// Gives the player what fits. How many the stack loses: in creative all of it, room or not, as always.
fn give(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) -> u32 {
    let Some(slots) = player.inventory_slots(&*host) else {
        return 0;
    };
    let main = slots.iter().filter(|(slot, _)| *slot < SLOTS);
    let main: Vec<(bool, u32)> = main
        .map(|(_, there)| (there.is_stackable_with(stack), there.count()))
        .collect();
    let most = host.max_stack_size(stack.item()).unwrap_or(1);
    let room = fits(&main, most, stack.count());
    if room > 0 {
        let mut part = stack.clone();
        // The engine plays the pickup sound.
        if part.set_count(room).is_err() || player.give_stack(host, part).is_err() {
            return 0;
        }
    }
    if player.is_creative(&*host) == Some(true) {
        stack.count()
    } else {
        room
    }
}

/// Tells the clients what the item trails, when that changes.
fn mark_trail(host: &mut dyn ServerHost, holder: Holder, kind: i16) {
    let known = TRAIL.get_existing(host, holder).ok().flatten();
    if known.unwrap_or(NO_TRAIL) != kind
        && let Err(error) = TRAIL.set(host, holder, kind)
    {
        log::error!("a following item has no trail: {error:?}");
    }
}

/// The sparkle or bubble behind a following item at `at`, once a client tick (`projectiles::client_tick`).
pub fn trail(host: &mut dyn ClientHost, entity: EntityRef, at: [f64; 3]) {
    let kind = TRAIL.get_existing(host, Holder::Entity(entity.id()));
    let from = around(middle(at), 0.125);
    match kind {
        Ok(Some(BUBBLES)) => particle_block::crucible_bubble(host, from, BUBBLE_COLOR),
        Ok(Some(kind)) if kind != NO_TRAIL => {
            particle_light::sparkle(host, from, SPARKLE_SIZE, kind.into(), 0.0);
        }
        _ => {}
    }
}

// Drawing.

const GLOW: &str = "thaumrust_3:dynamic/magic_item_glow";
const GLOW_STEPS: u32 = 64;
const RAYS: usize = 10;
/// The most stacks kept for drawing before they are looked up anew.
const KEPT: usize = 512;

/// Made in `client_tick_post`.
pub static RAY_TEXTURE: RayTexture = RayTexture::new(GLOW, GLOW_STEPS, glow_pixels);
/// The stacks of the entities in view, by entity id: a renderer has no host to read one with.
static STACKS: Mutex<BTreeMap<u32, (Compound, ItemStack)>> = Mutex::new(BTreeMap::new());

/// `register_entity_renderers`.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    for (kind, glows) in [(MAGIC_ITEM, true), (FOLLOWING_ITEM, false)] {
        let renderer = Arc::new(Floating { glows });
        event.renderers.register(kind.into(), renderer);
    }
}

/// `register_entity_render_state_modifiers`: finds the stack to draw.
pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    for kind in [MAGIC_ITEM, FOLLOWING_ITEM] {
        event.modifiers.register(kind.into(), Arc::new(Carried));
    }
}

/// From white at the root of a ray to clear magenta at its end.
fn glow_pixels() -> Vec<u8> {
    let steps = 0..GLOW_STEPS;
    steps
        .flat_map(|step| {
            let left = (255 - step * 255 / (GLOW_STEPS - 1)) as u8;
            [255, left, 255, left]
        })
        .collect()
}

struct Carried;

impl EntityRenderStateModifier for Carried {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        _values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let shown = host.query(&SHOWN).map_err(|error| format!("{error:?}"))?;
        let Ok(Some(item)) = shown.get(AttachmentHolder::Entity(entity)) else {
            return Ok(());
        };
        let mut stacks = STACKS.lock().unwrap_or_else(PoisonError::into_inner);
        if stacks
            .get(&entity.id())
            .is_some_and(|(known, _)| *known == item)
        {
            return Ok(());
        }
        if stacks.len() >= KEPT {
            stacks.clear();
        }
        if let Some(stack) = ItemStack::from_saved_nbt(host, &item) {
            stacks.insert(entity.id(), (item, stack));
        }
        Ok(())
    }
}

/// How many items a stack is drawn as.
fn copies(count: u32) -> u32 {
    match count {
        0..=1 => 1,
        2..=5 => 2,
        6..=20 => 3,
        21..=40 => 4,
        _ => 5,
    }
}

/// How high it bobs, in blocks.
fn bob(age: f32, phase: f32) -> f32 {
    (age / 10.0 + phase).sin() * 0.1 + 0.1
}

/// A stack as an item lying in the world: it bobs and turns. A magic item has rays of light around it.
struct Floating {
    glows: bool,
}

impl EntityRenderer for Floating {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let phase = LegacyRandom::new(i64::from(entity.id)).next_float() * 360.0;
        draw.translate([0.0, HALF as f32 + bob(entity.age, phase), 0.0]);
        if self.glows
            && let Some(glow) = RAY_TEXTURE.render_type()
        {
            draw.push();
            draw.translate([0.0, 0.15, 0.0]);
            rays(draw, glow, entity.age);
            draw.pop();
        }
        let stacks = STACKS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some((_, stack)) = stacks.get(&entity.id) else {
            return Ok(());
        };
        let turn = (entity.age / 20.0 + phase).to_degrees();
        draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
        let mut random = LegacyRandom::new(187);
        let count = copies(stack.count());
        for i in 0..count {
            let mut off = [0.0, 0.0, (i as f32 - (count - 1) as f32 / 2.0) * 0.08];
            if i > 0 {
                off[0] = (random.next_float() * 2.0 - 1.0) * 0.075;
                off[1] = (random.next_float() * 2.0 - 1.0) * 0.075;
            }
            draw.push();
            draw.translate(off);
            draw.item(stack, ItemDisplayContext::Ground, None, entity.id as i32);
            draw.pop();
        }
        Ok(())
    }
}

/// `RenderSpecialItem#doRenderItem`: ten rays that grow in the first ten ticks and turn slowly.
fn rays(draw: &mut dyn BlockEntityDrawContext, glow: RenderTypeRef, age: f32) {
    let grown = age.min(10.0) / 10.0 / 30.0;
    let mut random = LegacyRandom::new(245);
    draw.unlit(true);
    for _ in 0..RAYS {
        for turn in 0..6 {
            let axis = std::array::from_fn(|i| if i == turn % 3 { 1.0 } else { 0.0 });
            let more = if turn == 5 { age / 500.0 * 360.0 } else { 0.0 };
            draw.rotate_about(axis, random.next_float() * 360.0 + more, [0.0; 3]);
        }
        let long = (random.next_float() * 20.0 + 5.0) * grown;
        let wide = (random.next_float() * 2.0 + 1.0) * grown;
        let ends = [
            [-0.866 * wide, long, -0.5 * wide],
            [0.866 * wide, long, -0.5 * wide],
            [0.0, long, wide],
        ];
        for i in 0..3 {
            let corners = [[0.0; 3], ends[i], ends[(i + 1) % 3], [0.0; 3]];
            let uv = [[0.5, 0.0], [0.5, 1.0], [0.5, 1.0], [0.5, 0.0]];
            draw.textured_quad(glow, corners, uv, 0xFF_FFFF);
        }
    }
    draw.unlit(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-9)
    }

    fn following(goal: [f64; 3]) -> Held {
        Held {
            goal: Some(goal),
            follows: Some(7),
            through: true,
            ..Held::default()
        }
    }

    #[test]
    fn an_item_touches_the_cactus_it_lies_against() {
        // A cactus stops it a sixteenth inside its cell.
        let beside = 1.0 - 1.0 / 16.0 + HALF;
        assert_eq!(touched([beside, 0.0, 0.5]), [[0, 0, 0], [1, 0, 0]]);
        assert_eq!(touched([1.0 + HALF, 0.0, 0.5]), [[1, 0, 0]]);
    }

    #[test]
    fn a_magic_item_at_rest_hangs() {
        let mut held = Held::default();
        for _ in 0..100 {
            held.weigh();
            assert_eq!(held.go(&[]), ([0.0; 3], false));
            held.slow(None);
        }
    }

    #[test]
    fn gravity_ends_a_rise_and_leaves_a_slow_fall_to_drag() {
        let mut held = Held {
            velocity: [0.0, 0.2, 0.0],
            ..Held::default()
        };
        held.weigh();
        assert!((held.velocity[1] - 0.16).abs() < 1.0e-9);
        held.velocity[1] = -0.02;
        held.weigh();
        assert_eq!(held.velocity[1], -0.02);
        held.slow(None);
        assert!((held.velocity[1] + 0.0175).abs() < 1.0e-9);
    }

    #[test]
    fn what_the_crucible_makes_rises_until_drag_stops_it() {
        let mut held = rising([0.0; 2]);
        held.weigh();
        assert_eq!(held.velocity, [0.0, 0.1, 0.0]);
        for _ in 0..200 {
            held.slow(None);
            held.weigh();
            assert!((0.0..0.1).contains(&held.velocity[1]));
        }
        assert_eq!(held.velocity, [0.0; 3]);
    }

    #[test]
    fn a_wands_book_has_no_gravity_and_no_motion() {
        let mut held = Held {
            gravity: 0.0,
            velocity: [0.0, -0.5, 0.0],
            ..Held::default()
        };
        held.weigh();
        assert_eq!(held.velocity[1], 0.0);
    }

    #[test]
    fn a_following_item_speeds_up_to_a_block_a_tick() {
        let mut held = following([100.0, 0.0, 0.0]);
        assert!(held.steer([0.0; 3]));
        assert!(close(held.velocity, [1.0 / 19.0, 0.0, 0.0]));
        for _ in 0..30 {
            held.steer([0.0; 3]);
        }
        assert!(close(held.velocity, [1.0, 0.0, 0.0]));
    }

    #[test]
    fn it_reaches_a_target_23_blocks_off_within_a_hundred_ticks() {
        let mut held = following([0.0, 1.0, -23.0]);
        let mut ticks = 0;
        while held.goal.is_some() {
            held.steer(middle(held.at));
            let (step, _) = held.go(&[]);
            held.at = std::array::from_fn(|i| held.at[i] + step[i]);
            held.slow(None);
            ticks += 1;
            assert!(ticks < 100);
        }
        assert!(held.follows.is_none() && !held.through);
    }

    #[test]
    fn within_half_a_block_it_lets_go_and_then_falls() {
        let mut held = following([0.4, 0.0, 0.0]);
        held.velocity = [1.0, 0.0, 0.0];
        held.steer([0.0; 3]);
        assert!(close(held.velocity, [0.1, 0.0, 0.0]));
        assert!(held.goal.is_none() && held.follows.is_none() && !held.through);
        assert!(!held.steer([0.0; 3]));
        assert!((held.velocity[1] + 0.04).abs() < 1.0e-9);
    }

    #[test]
    fn it_passes_through_blocks_only_on_its_way_to_an_entity() {
        let wall = [[1.0, 0.0, -1.0, 2.0, 2.0, 1.0]];
        let mut held = following([5.0, 0.0, 0.0]);
        held.velocity = [2.0, 0.0, 0.0];
        assert_eq!(held.go(&wall).0, [2.0, 0.0, 0.0]);
        held.through = false;
        assert!(close(held.go(&wall).0, [1.0 - HALF, 0.0, 0.0]));
        assert_eq!(held.velocity[0], 0.0);
    }

    #[test]
    fn the_ground_stops_a_fall_and_slows_a_slide() {
        let mut held = Held {
            at: [0.5, 1.1, 0.5],
            velocity: [0.1, -0.3, 0.0],
            ..Held::default()
        };
        let (step, on_ground) = held.go(&[FLOOR]);
        assert!(on_ground && close(step, [0.1, -0.1, 0.0]));
        held.slow(Some(FRICTION));
        assert!(close(held.velocity, [0.0588, 0.0, 0.0]));
        // Beside the block it falls past.
        assert_eq!(sweep([1.5, 1.1, 0.5], [0.0, -0.3, 0.0], &[FLOOR])[1], -0.3);
    }

    #[test]
    fn a_block_pushes_it_out_by_the_nearest_open_side() {
        let at = [0.2, 0.5, 0.9];
        assert_eq!(way_out(at, [true; 6]), Some((2, 1.0)));
        let but_south = [true, true, true, true, true, false];
        assert_eq!(way_out(at, but_south), Some((0, -1.0)));
        assert_eq!(way_out(at, [false; 6]), None);
    }

    #[test]
    fn it_ends_at_its_lifespan() {
        let mut held = Held {
            age: 5998,
            ..Held::default()
        };
        assert!(held.lives_on(0));
        assert!(!held.lives_on(0));
    }

    #[test]
    fn five_points_of_damage_end_it_and_lava_does_four() {
        let mut held = Held::default();
        assert!(held.lives_on(burns("minecraft:lava")));
        assert!(!held.lives_on(burns("minecraft:lava")));
        assert_eq!(burns("minecraft:fire"), 1);
        assert_eq!(burns("minecraft:water"), 0);
    }

    #[test]
    fn it_burns_on_after_fire_until_water_puts_it_out() {
        let after = |held: &mut Held| -> i32 {
            let ticks = (0..400).map(|_| held.smoulder("minecraft:air", false));
            ticks.sum()
        };
        let mut held = Held::default();
        assert_eq!(after(&mut held), 0);
        held.smoulder("minecraft:fire", false);
        let mut wet = held.clone();
        let mut rained_on = held.clone();
        assert_eq!(after(&mut held), 8);
        wet.smoulder("minecraft:water", true);
        assert_eq!(after(&mut wet), 0);
        rained_on.smoulder("minecraft:air", true);
        assert_eq!(after(&mut rained_on), 0);
        // A fire in the rain hurts, but does not set it alight.
        rained_on.smoulder("minecraft:fire", true);
        assert_eq!(after(&mut rained_on), 0);
        held.smoulder("minecraft:lava", false);
        assert_eq!(after(&mut held), 15);
    }

    #[test]
    fn a_blast_ends_it_unless_a_wall_hides_it() {
        let left = |seen| {
            let mut held = Held::default();
            let damage = blast_damage(2.0, 4.0, seen).unwrap();
            (held.survives(damage), held.health)
        };
        assert!(!left(1.0).0);
        assert_eq!(left(0.0), (true, 4));
    }

    #[test]
    fn a_blast_looks_at_eight_points_of_it() {
        let points = seen_points([[0.0; 3], [SIZE; 3]]);
        assert_eq!(points.len(), 8);
        assert!(points.iter().flatten().all(|c| (0.0..=SIZE).contains(c)));
    }

    #[test]
    fn a_player_takes_what_has_room() {
        assert_eq!(fits(&[], 64, 3), 3);
        assert_eq!(fits(&[(false, 64); 36], 64, 3), 0);
        let mut held = [(false, 64); 36];
        held[5] = (true, 62);
        assert_eq!(fits(&held, 64, 3), 2);
        assert_eq!(fits(&held[..35], 64, 3), 3);
        assert_eq!(fits(&[(true, 1); 36], 1, 1), 0);
    }

    #[test]
    fn a_player_reaches_a_block_to_each_side_but_not_up() {
        let player = [[-0.3, 0.0, -0.3], [0.3, 1.8, 0.3]];
        assert!(in_reach(player, [1.4, 1.0, 0.0]));
        assert!(!in_reach(player, [1.5, 1.0, 0.0]));
        assert!(!in_reach(player, [0.0, 1.9, 0.0]));
        assert!(!in_reach(player, [0.0, -0.3, 0.0]));
    }

    #[test]
    fn it_saves_all_but_its_target() {
        let item = Compound::from([("id".into(), Tag::String("minecraft:diamond".into()))]);
        let held = Held {
            item,
            health: 3,
            alight: 70,
            age: 1000,
            lifespan: 7000,
            gravity: 0.0,
            kind: 10,
            velocity: [0.1, -0.2, 0.3],
            ..following([1.0, 2.0, 3.0])
        };
        let loaded = Held::load(&held.save());
        assert!(loaded.goal.is_none() && loaded.follows.is_none() && !loaded.through);
        let expected = Held {
            goal: None,
            follows: None,
            through: false,
            ..held
        };
        assert_eq!(loaded, expected);
    }

    #[test]
    fn it_reads_the_keys_of_a_summon() {
        let nbt = Compound::from([
            ("Age".into(), Tag::Short(5880)),
            ("Health".into(), Tag::Short(5)),
            ("type".into(), Tag::Short(3)),
        ]);
        let held = Held::load(&nbt);
        assert_eq!((held.age, held.health, held.kind), (5880, 5, 3));
        assert_eq!((held.lifespan, held.gravity), (6000, 0.04));
    }

    #[test]
    fn the_engine_moves_it_by_the_step_it_was_given() {
        for (wet, drag) in [(false, ENGINE_DRAG), (true, ENGINE_WATER_DRAG)] {
            let step = [0.3, -0.7, 1.0];
            assert!(close(for_engine(step, wet).map(|c| c * drag), step));
        }
    }

    #[test]
    fn it_is_drawn_as_up_to_five_items_that_bob_a_fifth_of_a_block() {
        assert_eq!(
            [1, 2, 5, 6, 20, 21, 40, 41, 64].map(copies),
            [1, 2, 2, 3, 3, 4, 4, 5, 5]
        );
        assert!((0..200).all(|age| (0.0..=0.2001).contains(&bob(age as f32, 1.0))));
    }

    #[test]
    fn the_glow_fades_from_white_to_clear_magenta() {
        let pixels = glow_pixels();
        assert_eq!(pixels.len(), GLOW_STEPS as usize * 4);
        assert_eq!(pixels[..4], [255; 4]);
        assert_eq!(pixels[pixels.len() - 4..], [255, 0, 255, 0]);
    }
}
