use std::sync::Mutex;

<<<<<<< HEAD
=======
use rustbm::sentry::ammo::{GUN_DAMAGE, spend_one};
use rustbm::sentry::targeting::{
    AIM_TOLERANCE, Body, Kind, SHOT_WATTS, Sentry, Step, Supply, Targeting, detect_range,
};
use rustbm::sentry::turret::{MAX_HEALTH, NBT_DIR, NBT_HEALTH, NBT_PITCH, NBT_YAW, Queue, Turret};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Entity, Game, Stack};
use rustbm::sentry::ammo::{GUN_DAMAGE, spend_one};
use rustbm::sentry::targeting::{
    AIM_TOLERANCE, Body, Kind, SHOT_WATTS, Sentry, Step, Supply, Targeting, detect_range,
};
use rustbm::sentry::turret::{MAX_HEALTH, NBT_DIR, NBT_HEALTH, NBT_PITCH, NBT_YAW, Queue, Turret};

use super::{platform, saved_health};
use crate::glue::blast::roll;
use crate::glue::machine;

const BLOCK: &str = "gun_turret";
const ID: &str = "rustbm:gun_turret";
const PLATFORM: &str = "rustbm:turret_platform";
const AIR: &str = "minecraft:air";
const BULLET: &str = "rustbm:bullet";
const SHELL: &str = "rustbm:bullet_shell";
const SOUNDS: [&str; 2] = ["rustbm:machinegun1", "rustbm:machinegun2"];

const DAMAGE_TYPE: &str = "minecraft:explosion";

const AMMO_SLOTS: usize = 12;

const ANIMALS: [&str; 8] = [
    "minecraft:pig",
    "minecraft:sheep",
    "minecraft:cow",
    "minecraft:mooshroom",
    "minecraft:chicken",
    "minecraft:wolf",
    "minecraft:ocelot",
    "minecraft:rabbit",
];

const PERIOD: i64 = 4;

struct Kept {
    dimension: String,
    pos: [i32; 3],
    turret: Turret,
    targeting: Targeting,
    queue: Queue,
    bodies: Vec<Body>,
    entities: Vec<(u64, EntityRef)>,

    blocked: Vec<u64>,
}

static GUNS: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Gun) {
        log::error!("rustbm:{BLOCK}: {error:?}");
    }
}

struct Gun;

#[mod_api::horizon_part]
impl BlockPart for Gun {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        let Some(below) = level.block_state([x, y - 1, z]) else {
            return Some(false);
        };
        let states = level.block_states();
        Some(BlockMetadata::name(&states, below.block()).is_ok_and(|name| name == PLATFORM))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let [x, y, z] = event.click.pos;
        let below = [x, y - 1, z];
        super::screens::open(host, below, event.click.player, super::screens::AMMUNITION);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Gun {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let game = Game::at(host, event.level);
        drop_kept(game.level.dimension_id(), event.pos);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(home) = machine::home(&event.entity.nbt) {
            drop_kept(&home, pos);
        }
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let below = [pos[0], pos[1] - 1, pos[2]];
    let dimension = game.level.dimension_id();
    if game.native_block(below) != PLATFORM {
        drop_kept(dimension, pos);
        game.set_block(pos, AIR);
        game.pop_resource(
            pos,
            Stack {
                item: ID.into(),
                count: 1,
                damage: 0,
                extra: None,
            },
        );
        return;
    }
    let watts = game
        .native_with_mod_block_entity(below, |platform| machine::joules(&platform.nbt))
        .unwrap_or(0.0);
    let redstone = game.native_neighbor_signal(pos) > 0;
    machine::set_home(&mut entity.nbt, dimension);
    let mut kept = take(dimension, pos).unwrap_or_else(|| Kept::new(dimension, pos, &entity.nbt));

    if let Some(health) = saved_health(&entity.nbt) {
        kept.turret.health = health;
    }
    kept.turret.target_yaw = float(&entity.nbt, NBT_YAW);
    kept.turret.target_pitch = float(&entity.nbt, NBT_PITCH);
    if !redstone && watts > 0.0 {
        run(game, pos, below, watts, &mut kept);
    }
    save(&mut entity.nbt, &kept.turret);
    put(kept);
}

fn run(game: &mut Game, pos: [i32; 3], below: [i32; 3], watts: f64, kept: &mut Kept) {
    let now = u64::try_from(game.game_time()).unwrap_or(0);
    kept.turret.update_rotation();
    if (game.game_time() + phase(pos)).rem_euclid(PERIOD) == 0 {
        (kept.bodies, kept.entities) = scan(game, pos, below);
        kept.blocked.clear();
    }
    for body in &mut kept.bodies {
        body.seen = !kept.blocked.contains(&body.id);
    }

    let sentry = Sentry {
        pos: centre(pos),
        range: detect_range(0),
        platform: true,
    };
    let ammo = bullet_slot(game, below);
    let supply = Supply {
        watts,
        ammo: ammo.is_some(),
    };
    let step = {
        let turret = &kept.turret;
        let muzzle = turret.muzzle(pos);
        let bodies = &kept.bodies;
        kept.targeting.tick(&sentry, bodies, now, supply, |id| {
            aimed(turret, muzzle, bodies, id)
        })
    };

    let step = match step {
        Step::Aim(id) | Step::Fire(id) if !sees(game, pos, &kept.turret, &kept.bodies, id) => {
            kept.blocked.push(id);
            kept.targeting.target = None;
            Step::Idle
        }
        other => other,
    };
    match step {
        Step::Idle => {}
        Step::Aim(id) => {
            let muzzle = kept.turret.muzzle(pos);
            if let Some(body) = kept.bodies.iter().find(|b| b.id == id) {
                kept.turret.look_at(muzzle, body.eye);
            }
        }
        Step::Fire(id) => {
            if let Some(slot) = ammo {
                fire(game, pos, below, slot, id, kept);
            }
        }
    }
    if kept.targeting.target.is_none() {
        if kept.queue.is_empty() {
            kept.queue.patrol(&mut kept.turret, |n| roll(game, n));
        }
        kept.queue.update(&mut kept.turret);
    }
}

fn fire(game: &mut Game, pos: [i32; 3], below: [i32; 3], slot: u32, id: u64, kept: &Kept) {
    let _ = game.native_with_mod_block_entity(below, |platform| {
        let left = machine::joules(&platform.nbt) - SHOT_WATTS;
        machine::set_joules(&mut platform.nbt, left);
    });
    game.sync(below);
    spend_bullet(game, below, slot);
    if roll(game, 10) != 0
        && let Some((_, target)) = kept.entities.iter().find(|(eid, _)| *eid == id)
    {
        let _ = target.hurt(game.host, DAMAGE_TYPE, GUN_DAMAGE, None, None);
    }

    if roll(game, 10) != 0 {
        game.pop_resource(
            pos,
            Stack {
                item: SHELL.into(),
                count: 1,
                damage: 0,
                extra: None,
            },
        );
    }
    let sound = SOUNDS[roll(game, 2).min(1) as usize];
    game.play_sound(sound, centre(pos), 5.0, 1.0);
}

fn scan(game: &mut Game, pos: [i32; 3], below: [i32; 3]) -> (Vec<Body>, Vec<(u64, EntityRef)>) {
    let range = detect_range(0);
    let at = centre(pos);
    let level = game.level;

    let lo = [at[0] - range, at[1] - 5.0, at[2] - range];
    let hi = [at[0] + range, at[1] + 5.0, at[2] + range];

    let users = game
        .native_with_mod_block_entity(below, |board| board.nbt.clone())
        .unwrap_or_default();
    let mut bodies = Vec::new();
    let mut entities = Vec::new();
    let mut attackers = Vec::new();
    for entity in level.entities_in(&*game.host, lo, hi).unwrap_or_default() {
        let Some(id) = entity.uuid(game.host).map(|uuid| uuid as u64) else {
            continue;
        };
        let host: &dyn ServerHost = &*game.host;
        let (Some(position), Some(living)) = (entity.position(host), host.living(entity)) else {
            continue;
        };
        let player = living.player(host);
        let kind_id = entity.kind(host).map(|k| k.id(host)).unwrap_or_default();
        let kind = if player.is_some() {
            Kind::Player
        } else if ANIMALS.contains(&kind_id.as_str()) {
            Kind::Animal
        } else {
            Kind::Mob
        };

        attackers.push(if player.is_some() {
            living.last_attacker(host)
        } else {
            None
        });
        bodies.push(Body {
            id,
            pos: position,
            eye: entity.eye_position(host).unwrap_or(position),
            kind,
            dead: entity.is_alive(host) == Some(false),
            invulnerable: entity.invulnerable_to_damage(host, DAMAGE_TYPE) == Some(true),
            creative: player.and_then(|p| p.is_creative(host)).unwrap_or(false),
            authorised: player.is_some()
                && entity
                    .name(host)
                    .is_some_and(|name| platform::level(&users, &name) >= platform::USER),

            seen: true,
            attacking: None,
        });
        entities.push((id, entity));
    }
    for (body, attacker) in bodies.iter_mut().zip(attackers) {
        if let Some(attacker) = attacker {
            body.attacking = attacker.uuid(game.host).map(|uuid| uuid as u64);
        }
    }
    (bodies, entities)
}

fn aimed(turret: &Turret, muzzle: [f64; 3], bodies: &[Body], id: u64) -> bool {
    bodies
        .iter()
        .find(|b| b.id == id)
        .is_some_and(|b| turret.is_looking_at(muzzle, b.eye, AIM_TOLERANCE))
}

fn leave(pos: [i32; 3], from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let out = (0..3)
        .filter(|&a| to[a] != from[a])
        .map(|a| {
            let side = f64::from(pos[a]) + if to[a] > from[a] { 1.0 } else { 0.0 };
            (side - from[a]) / (to[a] - from[a])
        })
        .fold(1.0, f64::min)
        .max(0.0);
    std::array::from_fn(|a| from[a] + (to[a] - from[a]) * (out + 1e-6).min(1.0))
}

fn sees(game: &Game, pos: [i32; 3], turret: &Turret, bodies: &[Body], id: u64) -> bool {
    let Some(body) = bodies.iter().find(|b| b.id == id) else {
        return true;
    };
    let host: &dyn ServerHost = &*game.host;
    match game.level.clip(
        host,
        leave(pos, turret.muzzle(pos), body.eye),
        body.eye,
        ClipBlock::Collider,
        ClipFluid::None,
    ) {
        Some(hit) => hit.miss,
        None => true,
    }
}

fn bullet_slot(game: &Game, below: [i32; 3]) -> Option<u32> {
    let slots = game.item_slots(below);
    let index = slots.iter().take(AMMO_SLOTS).position(|slot| {
        slot.as_ref()
            .is_some_and(|slot| game.stack(slot).item == BULLET)
    })?;
    u32::try_from(index).ok()
}

fn spend_bullet(game: &mut Game, below: [i32; 3], slot: u32) {
    let Some(held) = game.item_slot(below, slot) else {
        return;
    };
    let mut stack = game.stack(&held);
    let Some(left) = spend_one(stack.count) else {
        return;
    };
    stack.count = left;
    let next = if left == 0 { None } else { game.engine(&stack) };
    game.set_item_slot(below, slot, next);
}

impl Kept {
    fn new(dimension: &str, pos: [i32; 3], nbt: &Compound) -> Self {
        let turret = Turret::load(
            float(nbt, NBT_YAW),
            float(nbt, NBT_PITCH),
            saved_health(nbt).unwrap_or(MAX_HEALTH),
            machine::int(nbt, NBT_DIR),
        );
        Self {
            dimension: dimension.to_string(),
            pos,
            turret,
            targeting: Targeting::default(),
            queue: Queue::default(),
            bodies: Vec::new(),
            entities: Vec::new(),
            blocked: Vec::new(),
        }
    }
}

fn save(nbt: &mut Compound, turret: &Turret) {
    set_float(nbt, NBT_YAW, turret.target_yaw);
    set_float(nbt, NBT_PITCH, turret.target_pitch);
    machine::set_int(nbt, NBT_HEALTH, turret.health);
}

fn float(nbt: &Compound, key: &str) -> f32 {
    match nbt.get(&key.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => 0.0,
    }
}

fn set_float(nbt: &mut Compound, key: &str, value: f32) {
    nbt.insert(key.into(), Tag::Float(value.to_bits()));
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|c| f64::from(c) + 0.5)
}

fn phase(pos: [i32; 3]) -> i64 {
    (i64::from(pos[0]) * 7 + i64::from(pos[2]) * 13 + i64::from(pos[1])).rem_euclid(PERIOD)
}

fn take(dimension: &str, pos: [i32; 3]) -> Option<Kept> {
    let mut all = GUNS.lock().ok()?;
    let index = all
        .iter()
        .position(|k| k.pos == pos && k.dimension == dimension)?;
    Some(all.swap_remove(index))
}

fn put(kept: Kept) {
    if let Ok(mut all) = GUNS.lock() {
        all.push(kept);
    }
}

pub(super) fn drop_kept(dimension: &str, pos: [i32; 3]) {
    if let Ok(mut all) = GUNS.lock() {
        all.retain(|k| k.pos != pos || k.dimension != dimension);
    }
}
