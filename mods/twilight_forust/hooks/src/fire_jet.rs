use mod_api::*;
use rekkit_hooks::{Game, machine};
use std::sync::OnceLock;

const FIRE: &str = "twilight_forust:fire_jet";
const SMOKING: &str = "twilight_forust:smoking_block";
const LAVA: &str = "minecraft:lava";
const AIR: &str = "minecraft:air";
const AGE: &str = "age";
const POP_SOUND: &str = "minecraft:block.lava.pop";
const FIRE_SOUND: &str = "minecraft:block.fire.ambient";
const POP_TICKS: i64 = 20;
const POPPING_TICKS: i64 = 80;
const FLAME_TICKS: i64 = 60;
const FLAME_SOUND_TICKS: i64 = 4;
const FLAME_PARTICLE_TICKS: i64 = 2;
const FLAME_PARTICLES: i32 = 5;
const SMOKING_TICKS: i64 = 4;
const BURN_TICKS: i64 = 5;
const BURN_HALF_BOX: f64 = 2.0;
const BURN_DAMAGE: f32 = 2.0;
const BURN_FIRE_TICKS: i32 = 100;

static LAVA_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static FLAME_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static SMOKE_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();

struct Jet;

#[mod_api::horizon_part]
impl BlockPart for Jet {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(state) = level.block_state(pos)
            && level.state_property(state, "state") == Some("idle")
            && let Some(lava) = lava_below(&*level, pos)
        {
            ignite(level, pos, lava);
        }
        Flow::Cancel
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Jet {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if matches!(event.block, FIRE | SMOKING) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        match game.native_block(event.pos).as_str() {
            FIRE => fire_tick(&mut game, event),
            SMOKING => smoke(&mut game, event.pos),
            _ => {}
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = LAVA_PARTICLE.set(r.particle_key("minecraft:lava"));
    let _ = FLAME_PARTICLE.set(r.particle_key("minecraft:flame"));
    let _ = SMOKE_PARTICLE.set(r.particle_key("minecraft:large_smoke"));
    let entity = r
        .block_entity_type("fire_jet_device")
        .blocks(&["twilight_forust:fire_jet", "twilight_forust:smoking_block"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Jet) {
        log::error!("twilight_forust fire jets: {error:?}");
    }
}

fn smoke(game: &mut Game<'_>, pos: [i32; 3]) {
    let tick = game.game_time();
    if tick % SMOKING_TICKS != 0 {
        return;
    }
    let Some(&key) = SMOKE_PARTICLE.get() else {
        return;
    };
    let angle = tick as f64 / 10.0;
    let [x, y, z] = pos.map(f64::from);
    let level = game.level;
    level.send_particles(
        &mut *game.host,
        &ParticleOptions::simple(key),
        None,
        [x + 0.5, y + 1.05, z + 0.5],
        [angle.cos() * 0.05, 0.25, angle.sin() * 0.05],
        1.0,
        0,
    );
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

fn lava_below(level: &dyn LevelWriteHost, pos: [i32; 3]) -> Option<[i32; 3]> {
    for dx in -1..=1 {
        for dz in -1..=1 {
            let at = [pos[0] + dx, pos[1] - 1, pos[2] + dz];
            let Some(state) = level.block_state(at) else {
                continue;
            };
            if level.state_block(state) == Some(LAVA)
                && level.state_property(state, "level") == Some("0")
            {
                return Some(at);
            }
        }
    }
    None
}

fn ignite(level: &mut dyn LevelWriteHost, pos: [i32; 3], lava: [i32; 3]) {
    let Some(air) = level.block_state_id(AIR) else {
        return;
    };
    let Some(current) = level.block_state(pos) else {
        return;
    };
    let Some(popping) = level.state_with_property(current, "state", "popping") else {
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block(lava, air, flags);
    level.set_block(pos, popping, flags);
}

fn emit(game: &mut Game<'_>, pos: [i32; 3], key: &OnceLock<ParticleKey>, count: i32) {
    let Some(key) = key.get() else {
        return;
    };
    let options = ParticleOptions::simple(*key);
    let level = game.level;
    level.send_particles(
        &mut *game.host,
        &options,
        None,
        centre(pos),
        [0.5; 3],
        0.0,
        count,
    );
}

fn fire_tick(game: &mut Game<'_>, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let mut age: i64 = machine::get(&event.entity.nbt, AGE).unwrap_or(0);
    match game.native_block_property(pos, "state").as_deref() {
        Some("popping") => {
            age += 1;
            if age % POP_TICKS == 0 {
                game.play_sound(POP_SOUND, centre(pos), 1.0, 1.0);
                emit(game, pos, &LAVA_PARTICLE, 1);
            }
            if age >= POPPING_TICKS {
                game.native_set_block_property(pos, "state", "flame");
                age = 0;
            }
        }
        Some("flame") => {
            age += 1;
            if age % FLAME_SOUND_TICKS == 0 {
                game.play_sound(FIRE_SOUND, centre(pos), 1.0, 1.0);
            }
            if age % FLAME_PARTICLE_TICKS == 0 {
                emit(game, pos, &FLAME_PARTICLE, FLAME_PARTICLES);
                emit(game, pos, &SMOKE_PARTICLE, 1);
            }
            if age % BURN_TICKS == 0 {
                burn(game, pos);
            }
            if age >= FLAME_TICKS {
                game.native_set_block_property(pos, "state", "idle");
                age = 0;
            }
        }
        _ => {}
    }
    machine::put(&mut event.entity.nbt, AGE, &age);
}

fn burn(game: &mut Game<'_>, pos: [i32; 3]) {
    let level = game.level;
    let c = centre(pos);
    let min = [
        c[0] - BURN_HALF_BOX - 0.5,
        c[1] - BURN_HALF_BOX - 0.5,
        c[2] - BURN_HALF_BOX - 0.5,
    ];
    let max = [
        c[0] + BURN_HALF_BOX + 0.5,
        c[1] + BURN_HALF_BOX + 0.5,
        c[2] + BURN_HALF_BOX + 0.5,
    ];
    for entity in level.entities_in(&*game.host, min, max).unwrap_or_default() {
        if game.host.living(entity).is_none() {
            continue;
        }
        entity.set_remaining_fire_ticks(&mut *game.host, BURN_FIRE_TICKS);
        entity.hurt(
            &mut *game.host,
            "minecraft:in_fire",
            BURN_DAMAGE,
            None,
            None,
        );
    }
}
