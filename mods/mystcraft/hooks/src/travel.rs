use crate::ages;
use crate::commands;
use crate::worldgen::terrain;
use ex::commands::Gate;
use ex::linking::teleport;
use mod_api::*;
use rekkit_hooks::game::Game;
use std::sync::Mutex;

const HALF_WIDTH: f64 = 0.3;
const HEIGHT: f64 = 1.8;
const SEARCH_TRIES: usize = 1000;
const SEARCH_RANGE: u32 = 64;
const SETTLE_TICKS: u32 = 100;
const PARK_HEIGHT: f64 = 200.0;
pub const PORTAL_SOUND: &str = "myst.sound.link-portal";

struct Pending {
    uuid: u128,
    link: Link,
    mount: Option<EntityRef>,
    motion: [f64; 3],
    sound: &'static str,
    ticks: u32,
}

static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flags {
    pub disarm: bool,
    pub following: bool,
    pub intra: bool,
}

pub fn link_sound(flags: Flags, property: Option<&'static str>) -> &'static str {
    if flags.disarm {
        "myst.sound.link-disarm"
    } else if let Some(sound) = property {
        sound
    } else if flags.following {
        "myst.sound.link-following"
    } else if flags.intra {
        "myst.sound.link-intra"
    } else {
        "myst.sound.link"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub dimension: String,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub maintain_momentum: bool,
    pub generate_platform: bool,
    pub to_spawn: bool,
}

pub fn move_to(host: &mut dyn ServerHost, entity: EntityRef, link: &Link) -> bool {
    move_with(host, entity, link, Flags::default(), None)
}

pub fn move_with(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    link: &Link,
    flags: Flags,
    property: Option<&'static str>,
) -> bool {
    if entity.is_alive(&*host) != Some(true) {
        log::warn!("mystcraft: travel refused: the traveller is not alive");
        return false;
    }
    if host.level(&link.dimension).is_none()
        && link.dimension.starts_with("mystcraft:age_")
        && ages::slot_of(&link.dimension).is_none()
    {
        log::warn!(
            "mystcraft: travel refused: age {} is not bound",
            link.dimension
        );
        return false;
    }
    let from = entity.level(&*host).map(|level| level.dimension_id());
    let player = host
        .living(entity)
        .and_then(|living| living.player(&*host))
        .map(|player| player.uuid());
    if let Some(player) = player {
        let leaving = from.is_none_or(|from| commands::allowed(player, Gate::Depart, from));
        if !leaving {
            log::warn!("mystcraft: travel refused: the player may not leave their dimension");
            crate::items::linking::chat(host, player, "You may not leave this dimension.");
            return false;
        }
        if !commands::allowed(player, Gate::Entry, &link.dimension) {
            log::warn!(
                "mystcraft: travel refused: the player may not enter {}",
                link.dimension
            );
            crate::items::linking::chat(host, player, "You may not enter that dimension.");
            return false;
        }
    }
    let velocity = entity.velocity(&*host).unwrap_or_default();
    let vehicle = if entity.is_passenger(&*host) == Some(true) {
        entity.vehicle(&*host)
    } else {
        None
    };
    let sound = link_sound(flags, property);
    let source = entity.position(&*host);
    let source_level = entity.level(&*host);
    effects_at(host, source_level, source, sound);
    if vehicle.is_some() {
        entity.stop_riding(host);
    }
    let closed = host.level(&link.dimension).is_none();
    let pos = if closed {
        parked(link)
    } else {
        arrival(host, link)
    };
    if closed {
        entity.set_velocity(host, [0.0; 3]);
    }
    if !entity.teleport_to_level(host, &link.dimension, pos, Some([link.yaw, 0.0])) {
        log::warn!(
            "mystcraft: travel refused: the engine did not move the entity to {}",
            link.dimension
        );
        return false;
    }
    let motion = teleport::momentum(velocity, link.maintain_momentum, link.yaw);
    if let (true, Some(uuid)) = (closed, player) {
        if let Ok(mut queue) = PENDING.lock() {
            queue.push(Pending {
                uuid,
                link: link.clone(),
                mount: vehicle,
                motion,
                sound,
                ticks: SETTLE_TICKS,
            });
        }
    } else {
        finish(host, entity, vehicle, link, pos, motion, sound);
    }
    true
}

fn parked(link: &Link) -> [f64; 3] {
    let age = ages::slot_of(&link.dimension).filter(|_| link.to_spawn);
    if let Some(spot) = age.and_then(ages::spawn) {
        return spot;
    }
    if age.is_some() {
        let [x, _, z] = link.pos;
        return [x, PARK_HEIGHT, z];
    }
    link.pos
}

fn finish(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    mount: Option<EntityRef>,
    link: &Link,
    pos: [f64; 3],
    motion: [f64; 3],
    sound: &'static str,
) {
    if let Some(mount) = mount
        && mount.teleport_to_level(host, &link.dimension, pos, None)
    {
        entity.start_riding(host, mount, true);
    }
    entity.set_velocity(host, motion);
    let arrived = entity.position(&*host);
    let arrived_level = entity.level(&*host);
    effects_at(host, arrived_level, arrived, sound);
}

pub fn settle(host: &mut dyn ServerHost) {
    let Ok(mut queue) = PENDING.lock() else {
        return;
    };
    let waiting = std::mem::take(&mut *queue);
    for mut pending in waiting {
        let Some(entity) = host.player(pending.uuid).map(|player| player.entity()) else {
            log::warn!(
                "mystcraft: a traveller left before reaching {}; the arrival was dropped",
                pending.link.dimension
            );
            continue;
        };
        let here = entity
            .level(&*host)
            .map(|level| level.dimension_id().to_owned());
        let ready = host.level(&pending.link.dimension).is_some()
            && here.as_deref() == Some(pending.link.dimension.as_str());
        if ready {
            let pos = arrival(host, &pending.link);
            finish(
                host,
                entity,
                pending.mount,
                &pending.link,
                pos,
                pending.motion,
                pending.sound,
            );
            continue;
        }
        pending.ticks = pending.ticks.saturating_sub(1);
        if pending.ticks == 0 {
            log::warn!(
                "mystcraft: travel to {} timed out before the age opened; the arrival was dropped",
                pending.link.dimension
            );
            continue;
        }
        entity.set_velocity(host, [0.0; 3]);
        queue.push(pending);
    }
}

pub fn stopped() {
    if let Ok(mut queue) = PENDING.lock() {
        queue.clear();
    }
}

fn effects_at(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    at: Option<[f64; 3]>,
    sound: &'static str,
) {
    let Some(at) = at else {
        return;
    };
    if let (Some(level), Some(options)) = (level, crate::link_particle::options()) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.subsec_nanos());
        let scale = 0.5 + (nanos % 1000) as f32 / 1000.0;
        level.send_particles_data(host, &options, [scale, 0.0, 0.0, 0.0], at, [0.3; 3], 0.0, 6);
    }
    if let Some(mut game) = Game::new(&mut *host) {
        game.play_sound(sound, at, 1.0, 1.0);
    }
}

pub fn fall_to_spawn(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(level) = host.level("minecraft:overworld") else {
        return false;
    };
    let Some(spawn) = level.respawn_data(&*host) else {
        return false;
    };
    let [x, _, z] = spawn.pos;
    let Some(top) = dry_top(&*host, level, x, z) else {
        return false;
    };
    let link = Link {
        dimension: "minecraft:overworld".to_owned(),
        pos: [f64::from(x) + 0.5, f64::from(top), f64::from(z) + 0.5],
        yaw: spawn.yaw,
        maintain_momentum: false,
        generate_platform: false,
        to_spawn: false,
    };
    move_to(host, entity, &link)
}

fn arrival(host: &mut dyn ServerHost, link: &Link) -> [f64; 3] {
    let Some(level) = host.level(&link.dimension) else {
        return link.pos;
    };
    level.load_chunk(
        host,
        [
            (link.pos[0].floor() as i32) >> 4,
            (link.pos[2].floor() as i32) >> 4,
        ],
    );
    let slot = ages::slot_of(&link.dimension).filter(|_| link.to_spawn);
    let saved = slot.and_then(ages::spawn);
    let found = match (slot, saved) {
        (Some(slot), None) => search(&*host, level, slot),
        _ => None,
    };
    let base = match saved.or(found) {
        Some(spot) => spot,
        None if slot.is_some()
            || (link.generate_platform && !solid_below(&*host, level, link.pos)) =>
        {
            let spot = crate::worldgen::platform::platform(host, level, link.pos);
            if let Some(slot) = slot {
                ages::set_spawn(host, slot, spot);
            }
            return spot;
        }
        None => teleport::centred(link.pos),
    };
    let spot = lift(&*host, level, base);
    if let (Some(slot), Some(_)) = (slot, found) {
        ages::set_spawn(host, slot, spot);
    }
    spot
}

fn solid_below(host: &dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> bool {
    let [x, y, z] = pos;
    let under = [x.floor() as i32, y.floor() as i32 - 1, z.floor() as i32];
    let Some(state) = level.block_state(host, under) else {
        return true;
    };
    ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"]
        .iter()
        .all(|air| host.block_state_id(air) != Some(state))
}

fn search(host: &dyn ServerHost, level: LevelRef, slot: usize) -> Option<[f64; 3]> {
    let mut state = terrain::mix(ages::spec(slot)?.seed as u64);
    for attempt in 0..SEARCH_TRIES {
        let (x, z) = if attempt == 0 {
            (0, 0)
        } else {
            let mut axis =
                || terrain::roll(&mut state, 2 * SEARCH_RANGE + 1) as i32 - SEARCH_RANGE as i32;
            (axis(), axis())
        };
        if let Some(y) = dry_top(host, level, x, z) {
            return Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]);
        }
    }
    None
}

fn dry_top(host: &dyn ServerHost, level: LevelRef, x: i32, z: i32) -> Option<i32> {
    let heights = level
        .chunk_ref(host, [x >> 4, z >> 4])?
        .heightmap(host, Heightmap::MotionBlocking)?;
    let y = i32::from(*heights.get(((x & 15) + (z & 15) * 16) as usize)?);
    if !(1..=128).contains(&y) {
        return None;
    }
    let state = level.block_state(host, [x, y - 1, z])?;
    let air = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"]
        .iter()
        .any(|air| host.block_state_id(air) == Some(state));
    let wet = ["minecraft:water", "minecraft:lava"]
        .iter()
        .any(|liquid| host.block_state_id(liquid) == Some(state));
    (!air && !wet).then_some(y)
}

fn lift(host: &dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> [f64; 3] {
    teleport::lift(pos, |[x, y, z]: [f64; 3]| {
        level.no_collision(
            host,
            None,
            [
                x - HALF_WIDTH,
                y,
                z - HALF_WIDTH,
                x + HALF_WIDTH,
                y + HEIGHT,
                z + HALF_WIDTH,
            ],
        ) == Some(true)
    })
}
