//! What moves at a guide by itself: the builder guide's three cubes, the smoke and the flame.

use std::sync::{Arc, OnceLock};

use mod_api::*;
use ox::guide::builder_orbit::{COLOUR, faces};

use super::block_entity::{BUILDER, GUIDE};

/// Any plain, nearly white picture: the cubes have none in the original.
const PLAIN: &str = "block/white_concrete";
const FLAME: &str = "openblocks:cyan_flame";

struct Keys {
    guide: BlockKey,
    builder: BlockKey,
    smoke: ParticleKey,
    flame: ParticleKey,
    cyan: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = KEYS.set(Keys {
        guide: r.block_key(GUIDE),
        builder: r.block_key(BUILDER),
        smoke: r.particle_key("minecraft:smoke"),
        flame: r.particle_key("minecraft:flame"),
        cyan: r.particle_key(FLAME),
    });
}

pub fn draw(event: &mut BlockEntitySubmitEvent<'_>) {
    let draw = &mut *event.draw;
    let time = draw.animation_time();
    draw.unlit(true);
    draw.set_shade(false);
    for corners in faces(time) {
        draw.quad(PLAIN, corners, [0.25, 0.25, 0.75, 0.75], COLOUR);
    }
    draw.set_shade(true);
    draw.unlit(false);
}

/// Smoke and a flame, a builder guide's flame cyan (`func_149734_b` of both blocks).
pub fn block_animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let block = event.state.block();
    let builder = block == keys.builder;
    if !builder && block != keys.guide {
        return;
    }
    let [x, y, z] = event.pos.map(f64::from);
    let at = |up: f64| [x + 0.5, y + up, z + 0.5];
    let smoke = ParticleOptions::simple(keys.smoke);
    host.add_particle(&smoke, at(if builder { 0.8 } else { 0.7 }), [0.0; 3]);
    if !builder {
        host.add_particle(&ParticleOptions::simple(keys.flame), at(0.7), [0.0; 3]);
        return;
    }
    // It begins as the game's own flame does.
    let mut roll = || event.random.next_float();
    let from = at(0.7).map(|v| v + f64::from(roll() - roll()) * 0.05);
    let size: f32 = 0.1 * (roll() + 1.0);
    let life = (8.0 / (roll() * 0.8 + 0.2)).floor() + 4.0;
    let cyan = ParticleOptions::simple(keys.cyan);
    host.add_particle_data(&cyan, [size, life, 0.0, 0.0], from, [0.0; 3]);
}

pub fn register_particle_providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    event.providers.register(FLAME.into(), Arc::new(CyanFlame));
}

/// Drawn with the terrain as the game's own flame is, so it shows through the block it burns in.
pub fn register_particle_groups(event: &mut RegisterParticleGroupsEvent<'_>) {
    event.groups.push(ParticleGroup {
        id: FLAME.into(),
        blend: ParticleBlend::Opaque,
        particles: vec![FLAME.into()],
    });
}

/// The game's flame in another colour, which its own kind of particle cannot be given.
struct CyanFlame;

impl ParticleProvider for CyanFlame {
    fn tick(&self, particle: &mut ModParticle) {
        let [size, life, ..] = particle.state;
        particle.rgba = [0.0, 1.0, 1.0, 1.0];
        particle.lifetime = life as i32;
        let part = f64::from(particle.age) / life.max(1.0);
        particle.size = (size * (1.0 - part * part * 0.5)) as f32;
    }
}
