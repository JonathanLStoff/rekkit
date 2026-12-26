//! Archangel's Smite: the arrows it fires for its ammunition, and the homing that steers them in the air. Each
//! arrow is a vanilla arrow; this module steers its velocity once a tick, and a hit ends the steering.

use std::sync::{Mutex, MutexGuard};

use super::charged::{self, Held, Tool};
use super::kit;
use super::pay::{self, Coin};
use mod_api::*;
use rekkit_hooks::Game;

const ITEM: &str = "equivalent_rust_2:archangels_smite";
const ARROW: &str = "minecraft:arrow";
/// The ammunition of one arrow: the first way the player can pay whole is taken.
const AMMO: [Coin; 5] = [
    Coin::Klein(14),
    Coin::Items(ARROW, 1),
    Coin::Items("minecraft:dirt", 14),
    Coin::Items("minecraft:sand", 14),
    Coin::Items("minecraft:cobblestone", 14),
];
const SPEED: f32 = 1.5;
/// The fall per tick of an arrow with no target (the original's curvature).
const GRAVITY: f64 = 0.03;
/// Ticks an arrow flies before it steers.
const HOMING_AFTER: u32 = 3;
/// The reach of the search for a target.
const RANGE: f64 = 16.0;
/// How far a moved arrow may stray from the velocity it was sent with before it counts as having hit.
const EPS: f64 = 1e-6;

/// An arrow in the air: its level, its shooter, its aiming precision, its age and target, and the position and
/// velocity it was last sent with.
struct Arrow {
    entity: EntityRef,
    level: LevelRef,
    owner: u128,
    precision: f64,
    age: u32,
    target: Option<EntityRef>,
    at: [f64; 3],
    sent: Option<[f64; 3]>,
}

static ARROWS: Mutex<Vec<Arrow>> = Mutex::new(Vec::new());

fn arrows() -> MutexGuard<'static, Vec<Arrow>> {
    ARROWS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub struct Smite;

impl Tool for Smite {
    /// The release flips the active bit, as the toggle does.
    fn release(&self, game: &mut Game, held: &mut Held) {
        charged::toggle_base(game, held);
    }
    fn left_click(&self, game: &mut Game, _held: &mut Held) {
        shoot(game, 10);
    }
    fn active(&self, game: &mut Game, _held: &mut Held) {
        shoot(game, 1);
    }
}

/// The right click in air: one arrow, on the server.
struct SmiteUse;

#[mod_api::horizon_part]
impl ItemPart for SmiteUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        shoot(&mut game, 1);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ITEM);
    r.item_part(item, SmiteUse);
}

/// A uniform value in 0..1.
pub(super) fn unit(game: &mut Game) -> f64 {
    f64::from(kit::roll(game, 1_000_000)) / 1_000_000.0
}

/// Near-normal noise, mean 0 and deviation 1: the sum of twelve uniform values, less six.
fn gaussian(game: &mut Game) -> f64 {
    (0..12).map(|_| unit(game)).sum::<f64>() - 6.0
}

/// Fires `count` arrows, one per unit of ammunition, and stops when the player has none left.
fn shoot(game: &mut Game, count: u32) {
    let Some(owner) = game.player() else {
        return;
    };
    let Some([[x, y, z], look]) = game.sight() else {
        return;
    };
    let motion = look.map(|v| v * f64::from(SPEED));
    for _ in 0..count {
        if !pay::pay(game, &AMMO) {
            break;
        }
        let tone = 0.8 / (unit(game) * 0.4 + 0.8);
        game.play_sound("minecraft:entity.arrow.shoot", [x, y, z], 0.8, tone as f32);
        fire(game, owner, [x, y - 0.1, z], motion);
    }
}

/// Once a tick of each level: the arrows in the air steer. An arrow that has struck something, or is gone, ends.
pub fn tick(host: &mut dyn ServerHost, event: &mut LevelTickPostEvent) {
    let mine: Vec<Arrow> = arrows()
        .extract_if(.., |arrow| arrow.level == event.level)
        .collect();
    for mut arrow in mine {
        let mut game = Game::at(&mut *host, event.level).with_player(arrow.owner, None);
        if advance(&mut game, &mut arrow) {
            arrows().push(arrow);
        }
    }
}

/// Puts an arrow of `owner` in the air at `from`, flying at `motion`; it steers from here on. The engine throws no
/// arrows for a mod (`spawn_projectile_from_rotation` refuses them), so it is summoned.
pub fn fire(game: &mut Game, owner: u128, from: [f64; 3], motion: [f64; 3]) {
    let list = |values: [f64; 3]| Tag::List(values.map(|v| Tag::Double(v.to_bits())).into());
    let mut nbt = Compound::default();
    nbt.insert("Motion".into(), list(motion));
    nbt.insert("owner".into(), Tag::IntArray(uuid_ints(owner)));
    let dimension = game.level.dimension_id();
    let Some(id) = game.host.summon(dimension, ARROW, from, nbt) else {
        return;
    };
    let Some(entity) = game.host.entity(id) else {
        return;
    };
    let precision = 0.35 + unit(game) * 5.0;
    arrows().push(Arrow {
        entity,
        level: game.level,
        owner,
        precision,
        age: 0,
        target: None,
        at: from,
        sent: None,
    });
}

/// A uuid as the four ints of an NBT int array, most significant first.
fn uuid_ints(uuid: u128) -> Vec<i32> {
    let bytes = uuid.to_be_bytes();
    (0..4)
        .map(|i| {
            i32::from_be_bytes([
                bytes[4 * i],
                bytes[4 * i + 1],
                bytes[4 * i + 2],
                bytes[4 * i + 3],
            ])
        })
        .collect()
}

/// One tick of an arrow in the air; false when its flight is over.
fn advance(game: &mut Game, arrow: &mut Arrow) -> bool {
    let Some(at) = arrow.entity.position(&*game.host) else {
        return false;
    };
    if let Some(sent) = arrow.sent {
        // Anything but the velocity it was sent with means it struck a block or an entity.
        let moved: [f64; 3] = std::array::from_fn(|i| at[i] - arrow.at[i]);
        if !sent.iter().zip(moved).all(|(s, m)| (s - m).abs() < EPS) {
            return false;
        }
    }
    arrow.age += 1;
    if arrow.age > HOMING_AFTER {
        arrow.target = track(game, arrow, at);
    }
    let base = match arrow.sent {
        Some(sent) => sent,
        None => match arrow.entity.velocity(&*game.host) {
            Some(velocity) => velocity,
            None => return false,
        },
    };
    let velocity = match arrow.target.and_then(|target| centre(game, target)) {
        Some(to) => heading(game, at, to, arrow.precision),
        None => [base[0], base[1] - GRAVITY, base[2]],
    };
    arrow.entity.set_velocity(&mut *game.host, velocity);
    arrow.at = at;
    arrow.sent = Some(velocity);
    true
}

/// The target the arrow keeps while it is alive and in sight; otherwise the nearest one it can see.
fn track(game: &mut Game, arrow: &Arrow, at: [f64; 3]) -> Option<EntityRef> {
    match arrow.target {
        Some(target)
            if alive(game, target) && centre(game, target).is_some_and(|to| sees(game, at, to)) =>
        {
            Some(target)
        }
        _ => nearest(game, arrow, at),
    }
}

/// The living thing nearest the arrow within `RANGE` that it can see, the shooter left out.
fn nearest(game: &mut Game, arrow: &Arrow, at: [f64; 3]) -> Option<EntityRef> {
    let me = game.host.player(arrow.owner).map(|player| player.entity());
    let found = game
        .level
        .entities_in(&*game.host, at.map(|v| v - RANGE), at.map(|v| v + RANGE))
        .unwrap_or_default();
    let mut best: Option<(f64, EntityRef)> = None;
    for entity in found {
        if Some(entity) == me || game.host.living(entity).is_none() {
            continue;
        }
        let Some(pos) = entity.position(&*game.host) else {
            continue;
        };
        let dist: f64 = at.iter().zip(pos).map(|(a, b)| (a - b) * (a - b)).sum();
        if best.is_none_or(|(d, _)| dist < d)
            && centre(game, entity).is_some_and(|to| sees(game, at, to))
        {
            best = Some((dist, entity));
        }
    }
    best.map(|(_, entity)| entity)
}

fn alive(game: &Game, entity: EntityRef) -> bool {
    game.host
        .living(entity)
        .and_then(|living| living.health(&*game.host))
        .is_some_and(|health| health > 0.0)
}

/// Whether no block stands on the line from `from` to `to`.
fn sees(game: &Game, from: [f64; 3], to: [f64; 3]) -> bool {
    game.level
        .clip(&*game.host, from, to, ClipBlock::Collider, ClipFluid::None)
        .is_some_and(|hit| hit.miss)
}

fn centre(game: &Game, entity: EntityRef) -> Option<[f64; 3]> {
    let [min, max] = entity.bounding_box(&*game.host)?;
    Some(std::array::from_fn(|i| (min[i] + max[i]) / 2.0))
}

/// The velocity that carries an arrow from `from` towards `to` at its speed, with the aiming noise.
fn heading(game: &mut Game, from: [f64; 3], to: [f64; 3], precision: f64) -> [f64; 3] {
    let delta: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
    let len = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
    if len == 0.0 {
        return [0.0; 3];
    }
    let mut velocity = delta.map(|d| d / len);
    for component in &mut velocity {
        *component = (*component + gaussian(game) * 0.0075 * precision) * f64::from(SPEED);
    }
    velocity
}

/// `Hooks::server_stopped`: a stopped server takes its arrows with it.
pub fn stopped() {
    arrows().clear();
}
