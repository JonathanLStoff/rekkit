use std::sync::Mutex;

<<<<<<< HEAD
=======
use rustbm::sentry::ammo::{Ammo, railgun_ammo, spend_one};
use rustbm::sentry::turret::{
    MAX_HEALTH, NBT_DIR, NBT_HEALTH, NBT_PITCH, NBT_YAW, Turret, delta_from_rotation,
};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Entity, Game, Stack};
use rustbm::sentry::ammo::{Ammo, railgun_ammo, spend_one};
use rustbm::sentry::turret::{
    MAX_HEALTH, NBT_DIR, NBT_HEALTH, NBT_PITCH, NBT_YAW, Turret, delta_from_rotation,
};

use super::saved_health;
use crate::glue::explosive;
use crate::glue::machine::{self, FILLER, SEAT};
use crate::glue::protection;

const BLOCK: &str = "railgun";
const ID: &str = "rustbm:railgun";
const PLATFORM: &str = "rustbm:turret_platform";
const AIR: &str = "minecraft:air";
const BEDROCK: &str = "minecraft:bedrock";
const ANTIMATTER: &str = "rustbm:antimatter_bullet";
const RAILGUN_BULLET: &str = "rustbm:railgun_bullet";
const SOUND: &str = "rustbm:railgun";

const AMMO_SLOTS: usize = 12;

const SHOT_WATTS: f64 = 3_000_000.0;
const CHARGE_TICKS: u32 = 70;
const RANGE: f64 = 2000.0;

const CUBE: f64 = 50.0;

const BUILT: &str = "built";

const SEAT_KIND: &str = "minecraft:armor_stand";

const PITCH_MIN: f32 = -45.0;
const PITCH_MAX: f32 = 30.0;

struct Kept {
    dimension: String,
    pos: [i32; 3],
    turret: Turret,

    powered: bool,

    armed: bool,

    charge: u32,
    antimatter: bool,
}

static RAILS: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Railgun) {
        log::error!("rustbm:{BLOCK}: {error:?}");
    }
}

struct Railgun;

#[mod_api::horizon_part]
impl BlockPart for Railgun {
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
        click(host, event.click.pos, event.click.player)
    }
}

pub fn click(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> Option<InteractionResult> {
    let mut game = Game::new(host)?;
    if game.native_block(pos) != ID {
        return None;
    }
    let rider = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    match seats(&game, pos).into_iter().next() {
        Some(seat) => {
            let mut seated = false;
            for passenger in seat.passengers(&*game.host).unwrap_or_default() {
                seated |= passenger.uuid(game.host) == Some(player);
            }
            if seated {
                rider.stop_riding(game.host);
                seat.discard(game.host);
            }
        }
        None => mount(&mut game, pos, rider),
    }
    Some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockEntityPart for Railgun {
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
        for seat in seats(&game, event.pos) {
            seat.discard(game.host);
        }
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
            machine::clear_later(&home, vec![[pos[0], pos[1] + 1, pos[2]]]);
        }
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let below = [pos[0], pos[1] - 1, pos[2]];
    let above = [pos[0], pos[1] + 1, pos[2]];
    let dimension = game.level.dimension_id();
    let built = machine::flag(&entity.nbt, BUILT);
    let lost =
        game.native_block(below) != PLATFORM || (built && game.native_block(above) != FILLER);
    if lost {
        drop_kept(dimension, pos);
        for seat in seats(game, pos) {
            seat.discard(game.host);
        }
        if game.native_block(above) == FILLER {
            game.set_block(above, AIR);
        }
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
    if !built {
        game.set_block(above, FILLER);
        machine::set_flag(&mut entity.nbt, BUILT, true);
    }
    machine::set_home(&mut entity.nbt, dimension);
    let watts = game
        .native_with_mod_block_entity(below, |platform| machine::joules(&platform.nbt))
        .unwrap_or(0.0);
    let signal = game.native_neighbor_signal(pos) > 0;
    let mut kept =
        take(dimension, pos).unwrap_or_else(|| Kept::new(dimension, pos, &entity.nbt, signal));

    if let Some(health) = saved_health(&entity.nbt) {
        kept.turret.health = health;
    }
    kept.turret.target_yaw = float(&entity.nbt, NBT_YAW);
    kept.turret.target_pitch = float(&entity.nbt, NBT_PITCH);
    rider_aim(game, pos, &mut kept.turret);
    run(game, pos, below, watts, signal, &mut kept);
    save(&mut entity.nbt, &kept.turret);
    put(kept);
}

pub(super) fn seats(game: &Game, pos: [i32; 3]) -> Vec<EntityRef> {
    let lo = [0, 1, 2].map(|i| f64::from(pos[i]) + if i == 1 { -0.5 } else { 0.25 });
    let hi = [0, 1, 2].map(|i| f64::from(pos[i]) + if i == 1 { 0.5 } else { 0.75 });
    let host: &dyn ServerHost = &*game.host;
    game.level
        .entities_in(host, lo, hi)
        .unwrap_or_default()
        .into_iter()
        .filter(|seat| {
            seat.tags(host)
                .is_some_and(|tags| tags.iter().any(|tag| tag == SEAT))
        })
        .collect()
}

fn mount(game: &mut Game, pos: [i32; 3], rider: EntityRef) {
    let dimension = game.level.dimension_id().to_string();
    let at = [0, 1, 2].map(|i| f64::from(pos[i]) + if i == 1 { 0.0 } else { 0.5 });
    let mut nbt = Compound::default();
    for flag in ["NoGravity", "Invisible", "Invulnerable", "Marker"] {
        nbt.insert(flag.into(), Tag::Byte(1));
    }
    let Some(id) = game.host.summon(&dimension, SEAT_KIND, at, nbt) else {
        return;
    };
    let Some(seat) = game.host.entity(id) else {
        return;
    };
    seat.add_tag(game.host, SEAT);
    if rider.start_riding(game.host, seat, true) {
        machine::seat_made(&dimension, pos, id);
    } else {
        seat.discard(game.host);
    }
}

fn rider_aim(game: &mut Game, pos: [i32; 3], turret: &mut Turret) {
    for seat in seats(game, pos) {
        let rider = seat
            .passengers(&*game.host)
            .and_then(|riders| riders.into_iter().next());
        let Some(rider) = rider else {
            seat.discard(game.host);
            continue;
        };
        let Some([yaw, pitch]) = rider.rotation(&*game.host) else {
            continue;
        };
        let clamped = pitch.clamp(PITCH_MIN, PITCH_MAX);
        if clamped != pitch {
            rider.set_rotation(game.host, yaw, clamped);
        }
        turret.target_yaw = yaw;
        turret.target_pitch = clamped;
        turret.yaw = yaw;
        turret.pitch = clamped;
    }
}

fn run(game: &mut Game, pos: [i32; 3], below: [i32; 3], watts: f64, signal: bool, kept: &mut Kept) {
    if !signal {
        kept.armed = false;
    } else if !kept.powered {
        kept.armed = true;
    }
    kept.powered = signal;
    if kept.armed && kept.charge == 0 && watts >= SHOT_WATTS {
        let antimatter = stock(game, below, ANTIMATTER);
        let railgun = stock(game, below, RAILGUN_BULLET);
        if let Some(ammo) = railgun_ammo(antimatter, railgun) {
            kept.armed = false;
            kept.antimatter = ammo == Ammo::AntimatterBullet;
            kept.charge = 1;
            spend(
                game,
                below,
                if kept.antimatter {
                    ANTIMATTER
                } else {
                    RAILGUN_BULLET
                },
            );
            let _ = game.native_with_mod_block_entity(below, |platform| {
                machine::set_joules(&mut platform.nbt, 0.0);
            });
            game.sync(below);
            game.play_sound(SOUND, centre(pos), 5.0, 1.0);
        }
    }
    if kept.charge > 0 {
        kept.charge += 1;
        if kept.charge >= CHARGE_TICKS {
            kept.charge = 0;
            shoot(game, pos, &kept.turret, kept.antimatter);
        }
    }
}

fn shoot(game: &mut Game, pos: [i32; 3], turret: &Turret, antimatter: bool) {
    let (size, hits) = if antimatter {
        (8.0_f32, 10)
    } else {
        (5.0_f32, 5)
    };

    let mut base = centre(pos);
    base[1] += 0.5;
    let out = delta_from_rotation(turret.target_yaw, turret.target_pitch - 10.0);
    let from = [0, 1, 2].map(|i| base[i] + out[i] * 1.9);
    let dir = delta_from_rotation(turret.target_yaw, turret.target_pitch);
    let to = [0, 1, 2].map(|i| from[i] + dir[i] * RANGE);
    for _ in 0..hits {
        let host: &dyn ServerHost = &*game.host;
        let Some(hit) = game
            .level
            .clip(host, from, to, ClipBlock::Collider, ClipFluid::None)
        else {
            continue;
        };
        if hit.miss {
            continue;
        }
        let at = hit.block;
        if protection::banned_railgun(&*game.host, game.level.dimension_id(), at) {
            continue;
        }
        if antimatter {
            remove_explosives(game, at);
        }
        if game.native_block(at) != BEDROCK {
            game.set_block(at, AIR);
        }
        let level = game.level;
        let _ = level.explode(
            game.host,
            None,
            centre(at),
            size,
            true,
            ExplosionInteraction::Block,
            ExplosionSettings::default(),
        );
    }
}

fn remove_explosives(game: &mut Game, at: [i32; 3]) {
    let middle = centre(at);
    let lo = middle.map(|c| c - CUBE);
    let hi = middle.map(|c| c + CUBE);
    let level = game.level;
    for entity in level.entities_in(&*game.host, lo, hi).unwrap_or_default() {
        let tags = entity.tags(&*game.host).unwrap_or_default();
        if explosive::is_lit(&tags) {
            entity.discard(game.host);
        }
    }
}

fn stock(game: &Game, below: [i32; 3], id: &str) -> u32 {
    game.item_slots(below)
        .iter()
        .take(AMMO_SLOTS)
        .flatten()
        .filter(|slot| game.stack(slot).item == id)
        .map(|slot| game.stack(slot).count)
        .sum()
}

fn spend(game: &mut Game, below: [i32; 3], id: &str) {
    let index = game
        .item_slots(below)
        .iter()
        .take(AMMO_SLOTS)
        .position(|slot| {
            slot.as_ref()
                .is_some_and(|slot| game.stack(slot).item == id)
        });
    let Some(slot) = index.and_then(|i| u32::try_from(i).ok()) else {
        return;
    };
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
    fn new(dimension: &str, pos: [i32; 3], nbt: &Compound, signal: bool) -> Self {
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

            powered: signal,
            armed: false,
            charge: 0,
            antimatter: false,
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

fn take(dimension: &str, pos: [i32; 3]) -> Option<Kept> {
    let mut all = RAILS.lock().ok()?;
    let index = all
        .iter()
        .position(|k| k.pos == pos && k.dimension == dimension)?;
    Some(all.swap_remove(index))
}

fn put(kept: Kept) {
    if let Ok(mut all) = RAILS.lock() {
        all.push(kept);
    }
}

pub(super) fn drop_kept(dimension: &str, pos: [i32; 3]) {
    if let Ok(mut all) = RAILS.lock() {
        all.retain(|k| k.pos != pos || k.dimension != dimension);
    }
}
