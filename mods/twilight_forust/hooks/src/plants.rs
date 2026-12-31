use mod_api::*;
use rekkit_hooks::{Game, machine};
use std::sync::{Mutex, OnceLock};

const JAR: &str = "twilight_forust:firefly_jar";
const JAR_PARTICLES: i32 = 2;
const HEDGE: &str = "twilight_forust:hedge";
const HEDGE_SPIDER: &str = "twilight_forust:hedge_spider";
const HEDGE_DAMAGE: f32 = 3.0;
const HEDGE_RANGE: f64 = 4.0;
const HEDGE_DELAY: i64 = 10;
const HEDGE_QUEUE: usize = 64;
const REACH: f64 = 4.5;
const LOOK_STEP: f64 = 0.25;
const INFESTED: &str = "twilight_forust:infested_towerwood";
const BORER: &str = "twilight_forust:towerwood_borer";
const CICADA_SOUND: &str = "minecraft:entity.bee.loop";
const CICADA_VOLUME: f32 = 1.0;
const SONG_TICKS: i64 = 100;
const PAUSE_TICKS: i64 = 100;
const PAUSE_SPAN: i64 = 100;
const SINGING: &str = "singing";
const LEFT: &str = "left";
const TORCHBERRY: &str = "twilight_forust:torchberry_plant";
const ROOT_STRANDS: &str = "twilight_forust:root_strands";
const ROOTS: &str = "twilight_forust:roots";
const FIDDLEHEAD: &str = "twilight_forust:fiddlehead";
const MUSHGLOOM: &str = "twilight_forust:mushgloom";
const GRASS: &str = "minecraft:grass_block";
const DIRT: &str = "minecraft:dirt";
const FARMLAND: &str = "minecraft:farmland";

const NOTE_TICKS: i64 = 5;

static GLOW_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static NOTE_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static HURTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static HEDGE_CHECKS: Mutex<Vec<(String, [i32; 3], i64)>> = Mutex::new(Vec::new());

pub fn clear() {
    if let Ok(mut hurts) = HURTS.lock() {
        hurts.clear();
    }
    if let Ok(mut checks) = HEDGE_CHECKS.lock() {
        checks.clear();
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = GLOW_PARTICLE.set(r.particle_key("minecraft:glow"));
    let _ = NOTE_PARTICLE.set(r.particle_key("minecraft:note"));
    let hedge = r.block_key(HEDGE);
    r.block_part(hedge, Hedge);
    let torchberry = r.block_key(TORCHBERRY);
    r.block_part(torchberry, Hanging);
    let root_strands = r.block_key(ROOT_STRANDS);
    r.block_part(root_strands, Hanging);
    let fiddlehead = r.block_key(FIDDLEHEAD);
    r.block_part(fiddlehead, Standing);
    let mushgloom = r.block_key(MUSHGLOOM);
    r.block_part(mushgloom, Mushgloom);
    let cicada = r.block_entity_type("cicada").blocks(&["cicada"]).build();
    if let Err(error) = r.block_entity_part(&cicada, Cicada) {
        log::error!("twilight_forust cicada: {error:?}");
    }
}

fn state_is(level: &dyn LevelHost, at: [i32; 3], names: &[&str]) -> bool {
    level
        .block_state(at)
        .and_then(|state| level.state_block(state))
        .is_some_and(|block| names.contains(&block))
}

struct Hedge;

#[mod_api::horizon_part]
impl BlockPart for Hedge {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if event.kind == HEDGE_SPIDER {
            return;
        }
        if let Ok(mut hurts) = HURTS.lock()
            && !hurts.contains(&(event.entity as u32))
        {
            hurts.push(event.entity as u32);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Ok(mut hurts) = HURTS.lock() else {
        return;
    };
    let Some(index) = hurts.iter().position(|&id| id == event.entity) else {
        return;
    };
    hurts.swap_remove(index);
    drop(hurts);
    if let Some(entity) = host.entity(event.entity) {
        let uuid = entity.uuid(&mut *host);
        if uuid.is_some_and(|uuid| spared(&*host, uuid)) {
            return;
        }
        let _ = entity.hurt(host, "minecraft:generic", HEDGE_DAMAGE, None, None);
    }
}

fn spared(host: &dyn Host, uuid: u128) -> bool {
    host.player(uuid).is_some_and(|player| {
        player.is_creative(host) == Some(true)
            || player.is_spectator(host) == Some(true)
            || player.may_fly(host) == Some(true)
    })
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.native_block(event.click.pos) != HEDGE || spared(&*game.host, event.click.player) {
        return;
    }
    let level = game.level;
    if let Some(player) = level.entity_by_uuid(&*game.host, EntityUuid(event.click.player)) {
        let _ = player.hurt(
            &mut *game.host,
            "minecraft:generic",
            HEDGE_DAMAGE,
            None,
            None,
        );
    }
}

pub fn left_click_block(host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
    let Some(game) = Game::new(host) else {
        return Flow::Continue;
    };
    if game.native_block(event.pos) != HEDGE {
        return Flow::Continue;
    }
    let due = game.game_time() + HEDGE_DELAY;
    let dimension = game.level.dimension_id().to_string();
    if let Ok(mut checks) = HEDGE_CHECKS.lock()
        && checks.len() < HEDGE_QUEUE
        && !checks
            .iter()
            .any(|(world, at, _)| *world == dimension && *at == event.pos)
    {
        checks.push((dimension, event.pos, due));
    }
    Flow::Continue
}

pub fn break_block(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    if event.cancelled {
        return;
    }
    let pos = event.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    let name = game.native_block(pos);
    if name == HEDGE {
        break_viewer(&mut *game.host, pos);
    } else if name == INFESTED {
        let dimension = game.level.dimension_id().to_string();
        let at = centre(pos);
        let _ = game.host.summon(&dimension, BORER, at, Compound::default());
    }
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|axis| f64::from(axis) + 0.5)
}

fn sees(eye: [f64; 3], look: [f64; 3], at: [i32; 3], range: f64) -> bool {
    let mut t = 0.0;
    while t <= range {
        let p = [0, 1, 2].map(|axis| eye[axis] + look[axis] * t);
        if p.map(|axis| axis.floor() as i32) == at {
            return true;
        }
        t += LOOK_STEP;
    }
    false
}

fn break_viewer(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let mut uuids = Vec::new();
    for player in host.players().server_players() {
        uuids.push(player.uuid());
    }
    let mut nearest: Option<(f64, u128)> = None;
    for uuid in uuids {
        if spared(&*host, uuid) {
            continue;
        }
        let Some(game) = Game::new(&mut *host) else {
            return;
        };
        let game = game.with_player(uuid, None);
        let Some([eye, look]) = game.sight() else {
            continue;
        };
        if !sees(eye, look, pos, REACH) {
            continue;
        }
        let c = centre(pos);
        let gap: f64 = [0, 1, 2]
            .map(|axis| (eye[axis] - c[axis]).powi(2))
            .iter()
            .sum();
        if nearest.is_none_or(|(best, _)| gap < best) {
            nearest = Some((gap, uuid));
        }
    }
    let Some((_, uuid)) = nearest else {
        return;
    };
    let Some(game) = Game::new(&mut *host) else {
        return;
    };
    if let Some(player) = game.level.entity_by_uuid(&*game.host, EntityUuid(uuid)) {
        let _ = player.hurt(
            &mut *game.host,
            "minecraft:generic",
            HEDGE_DAMAGE,
            None,
            None,
        );
    }
}

fn hedge_viewers(host: &mut dyn ServerHost, at: [i32; 3]) -> bool {
    let mut uuids = Vec::new();
    for player in host.players().server_players() {
        uuids.push(player.uuid());
    }
    let mut looked = false;
    for uuid in uuids {
        let Some(game) = Game::new(&mut *host) else {
            return looked;
        };
        let game = game.with_player(uuid, None);
        let Some(player) = game.level.entity_by_uuid(&*game.host, EntityUuid(uuid)) else {
            continue;
        };
        let Some([eye, look]) = game.sight() else {
            continue;
        };
        if !sees(eye, look, at, HEDGE_RANGE) {
            continue;
        }
        looked = true;
        let _ = player.hurt(
            &mut *game.host,
            "minecraft:generic",
            HEDGE_DAMAGE,
            None,
            None,
        );
    }
    looked
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let Some((now, dimension)) =
        Game::new(host).map(|game| (game.game_time(), game.level.dimension_id().to_string()))
    else {
        return;
    };
    let mut ready = Vec::new();
    if let Ok(mut checks) = HEDGE_CHECKS.lock() {
        checks.retain(|(world, at, due)| {
            if *world == dimension && *due <= now {
                ready.push(*at);
                false
            } else {
                true
            }
        });
    }
    for at in ready {
        if hedge_viewers(host, at)
            && let Ok(mut checks) = HEDGE_CHECKS.lock()
            && checks.len() < HEDGE_QUEUE
        {
            checks.push((dimension.clone(), at, now + HEDGE_DELAY));
        }
    }
}

fn hangs(level: &dyn LevelHost, event: &CanSurviveEvent) -> Option<bool> {
    let [x, y, z] = [event.pos.x, event.pos.y, event.pos.z];
    Some(state_is(
        level,
        [x, y + 1, z],
        &[ROOTS, ROOT_STRANDS, GRASS, DIRT],
    ))
}

struct Hanging;

#[mod_api::horizon_part]
impl BlockPart for Hanging {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        hangs(level, event)
    }
}

struct Standing;

#[mod_api::horizon_part]
impl BlockPart for Standing {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let [x, y, z] = [event.pos.x, event.pos.y, event.pos.z];
        Some(state_is(level, [x, y - 1, z], &[GRASS, DIRT, FARMLAND]))
    }
}

struct Mushgloom;

#[mod_api::horizon_part]
impl BlockPart for Mushgloom {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        Standing.can_survive(level, event)
    }
}

struct Cicada;

#[mod_api::horizon_part]
impl BlockPart for Cicada {}

#[mod_api::horizon_part]
impl BlockEntityPart for Cicada {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let mut left: i64 = machine::get(&event.entity.nbt, LEFT).unwrap_or(0);
        let mut singing: bool = machine::get(&event.entity.nbt, SINGING).unwrap_or(true);
        if left <= 0 {
            singing = !singing;
            if singing {
                left = SONG_TICKS;
                let pitch =
                    0.8 + 0.4 * cicada_span(pos, game.game_time()) as f32 / PAUSE_SPAN as f32;
                game.play_sound(CICADA_SOUND, centre(pos), CICADA_VOLUME, pitch);
            } else {
                left = PAUSE_TICKS + cicada_span(pos, game.game_time());
            }
        }
        if singing && left % NOTE_TICKS == 0 {
            note(&mut game, pos);
        }
        left -= 1;
        machine::put(&mut event.entity.nbt, LEFT, &left);
        machine::put(&mut event.entity.nbt, SINGING, &singing);
    }
}

fn note(game: &mut Game<'_>, pos: [i32; 3]) {
    let Some(&key) = NOTE_PARTICLE.get() else {
        return;
    };
    let options = ParticleOptions::simple(key);
    let level = game.level;
    level.send_particles(
        &mut *game.host,
        &options,
        None,
        centre(pos),
        [0.5; 3],
        0.0,
        1,
    );
}

fn cicada_span(pos: [i32; 3], now: i64) -> i64 {
    (i64::from(pos[0]) * 7 + i64::from(pos[1]) * 13 + i64::from(pos[2]) * 31 + now)
        .rem_euclid(PAUSE_SPAN)
}

pub fn animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let own = host
        .block_key(JAR)
        .and_then(|key| host.block_state_default(key));
    if own != Some(event.state) {
        return;
    }
    let Some(&glow) = GLOW_PARTICLE.get() else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    for _ in 0..JAR_PARTICLES {
        let dx = f64::from(event.random.next_int_bound(8).unwrap_or(0)) / 8.0 - 0.5;
        let dy = f64::from(event.random.next_int_bound(8).unwrap_or(0)) / 8.0;
        let dz = f64::from(event.random.next_int_bound(8).unwrap_or(0)) / 8.0 - 0.5;
        host.add_particle(
            &ParticleOptions::simple(glow),
            [x + 0.5 + dx * 0.3, y + 0.1 + dy * 0.7, z + 0.5 + dz * 0.3],
            [0.0; 3],
        );
    }
}
