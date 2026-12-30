//! Glue for the particles: the mod's particle types, how they blend, and what every maker of particles needs
//! (the count by setting, the distance limit, the random draws). The motion of each is in its own module.
//!
//! A type is a line in `TYPES`, its sprites in `particles/<name>.json` (of size 0, as a particle is drawn once
//! before its first tick) and its provider in `providers`.

use super::{particle_block, particle_bore, particle_light};
use mod_api::*;
use std::sync::{Mutex, OnceLock, PoisonError};

pub const SPARKLE: &str = "thaumrust_3:sparkle";
pub const DARK_SPARKLE: &str = "thaumrust_3:dark_sparkle";
pub const WISP: &str = "thaumrust_3:wisp";
pub const DARK_WISP: &str = "thaumrust_3:dark_wisp";
pub const ARC: &str = "thaumrust_3:arc";
pub const BUBBLE: &str = "thaumrust_3:bubble";
pub const BURST: &str = "thaumrust_3:burst";
pub const SMOKE_SPIRAL: &str = "thaumrust_3:smoke_spiral";
pub const BORE_SPARKLE: &str = "thaumrust_3:bore_sparkle";
pub const LAVA_SPARK: &str = "thaumrust_3:lava_spark";

/// Every type, and whether it glows (adds its light to what is behind it) or covers.
const TYPES: [(&str, ParticleBlend); 10] = [
    (SPARKLE, ParticleBlend::Additive),
    (DARK_SPARKLE, ParticleBlend::Translucent),
    (WISP, ParticleBlend::Additive),
    (DARK_WISP, ParticleBlend::Translucent),
    (ARC, ParticleBlend::Additive),
    (BUBBLE, ParticleBlend::Additive),
    (BURST, ParticleBlend::Additive),
    (SMOKE_SPIRAL, ParticleBlend::Translucent),
    (BORE_SPARKLE, ParticleBlend::Additive),
    (LAVA_SPARK, ParticleBlend::Translucent),
];

static KEYS: OnceLock<Vec<(&str, ParticleKey)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    KEYS.get_or_init(|| TYPES.map(|(id, _)| (id, r.particle_key(id))).to_vec());
}

/// `register_particle_groups`.
pub fn groups(groups: &mut Vec<ParticleGroup>) {
    for (name, blend) in [
        ("thaumrust_3:glowing", ParticleBlend::Additive),
        ("thaumrust_3:covering", ParticleBlend::Translucent),
    ] {
        let particles = TYPES.iter().filter(|(_, of)| *of == blend);
        groups.push(ParticleGroup {
            id: name.into(),
            blend,
            particles: particles.map(|(id, _)| (*id).into()).collect(),
        });
    }
}

/// `register_particle_providers`.
pub fn providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    particle_light::providers(event);
    particle_block::providers(event);
    particle_bore::providers(event);
}

/// Makes one particle. Its provider finds `data` as the particle's `state` in the first tick.
/// The engine shows none beyond 32 blocks from the camera or on minimal, and two of three on decreased.
pub fn add(host: &mut dyn ClientHost, id: &str, data: [f32; 4], at: [f64; 3], velocity: [f64; 3]) {
    let keys = KEYS.get().map_or(&[][..], Vec::as_slice);
    if let Some((_, key)) = keys.iter().find(|(of, _)| *of == id) {
        host.add_particle_data(&ParticleOptions::simple(*key), data, at, velocity);
    }
}

/// `ClientProxy#particleCount`: how many particles stand for `base` on a setting (0 all, 1 decreased, 2 minimal).
pub fn count(setting: u8, base: i32) -> i32 {
    match setting {
        2 => 0,
        1 => base,
        _ => base * 2,
    }
}

/// `count` on this client's setting.
pub fn count_here(host: &dyn ClientHost, base: i32) -> i32 {
    count(host.graphics_options().particles, base)
}

/// Whether the player is near enough to `at` for a particle that is seen for `limit` blocks.
pub fn in_sight(host: &dyn ClientHost, at: [f64; 3], limit: f64) -> bool {
    let player = host.local_player().map(|player| player.entity());
    let feet = player.and_then(|player| player.position(host));
    feet.is_some_and(|feet| within(feet, at, limit))
}

fn within(a: [f64; 3], b: [f64; 3], limit: f64) -> bool {
    let square: f64 = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum();
    square <= limit * limit
}

/// The particles' own random numbers: the client's level lends none.
fn with_random<T>(draw: impl FnOnce(&mut LegacyRandom) -> T) -> T {
    static RANDOM: Mutex<Option<LegacyRandom>> = Mutex::new(None);
    let mut random = RANDOM.lock().unwrap_or_else(PoisonError::into_inner);
    draw(random.get_or_insert_with(|| LegacyRandom::new(3)))
}

/// Draws of 0 to 1.
pub fn draws<const N: usize>() -> [f32; N] {
    with_random(|random| std::array::from_fn(|_| random.next_float()))
}

/// A draw of 0 to `bound` - 1.
pub fn below(bound: i32) -> i32 {
    with_random(|random| random.next_int_bound(bound).unwrap_or(0))
}

/// A draw around 0, mostly within 1 of it.
pub fn gaussian() -> f64 {
    with_random(|random| random.next_gaussian())
}

/// The scale a vanilla particle of the original's version starts with: 1 to 2.
pub fn base_scale(draw: f32) -> f32 {
    (draw * 0.5 + 0.5) * 2.0
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::path::Path;

    /// A particle as the engine gives it to the provider in its first tick.
    pub fn spawned(at: [f64; 3], velocity: [f64; 3], data: [f32; 4]) -> ModParticle {
        ModParticle {
            position: at,
            previous: at,
            velocity,
            age: 0,
            lifetime: 60,
            size: 0.0,
            rgba: [1.0; 4],
            frame: 0,
            removed: false,
            state: data.map(f64::from),
        }
    }

    /// One tick of the engine and the provider. False once the particle is gone.
    pub fn step(provider: &dyn ParticleProvider, particle: &mut ModParticle) -> bool {
        particle.previous = particle.position;
        if particle.age >= particle.lifetime {
            return false;
        }
        particle.age += 1;
        provider.tick(particle);
        !particle.removed
    }

    #[test]
    fn the_count_follows_the_particle_setting() {
        assert_eq!([0, 1, 2].map(|setting| count(setting, 10)), [20, 10, 0]);
        assert_eq!([0, 1, 2].map(|setting| count(setting, 2)), [4, 2, 0]);
    }

    #[test]
    fn the_distance_limit_is_a_ball() {
        assert!(within([0.0; 3], [50.0, 0.0, 0.0], 50.0));
        assert!(!within([0.0; 3], [50.1, 0.0, 0.0], 50.0));
        assert!(!within([0.0; 3], [40.0, 0.0, 40.0], 50.0));
    }

    #[test]
    fn draws_stay_in_their_ranges() {
        assert!(draws::<100>().iter().all(|draw| (0.0..1.0).contains(draw)));
        assert!((0..100).all(|_| (0..6).contains(&below(6))));
        assert_eq!([0.0, 1.0].map(base_scale), [1.0, 2.0]);
    }

    #[test]
    fn every_type_has_its_sprites_and_one_group() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/assets/thaumrust_3");
        for (id, _) in TYPES {
            let name = id.strip_prefix("thaumrust_3:").unwrap();
            let json = std::fs::read(content.join(format!("particles/{name}.json"))).unwrap();
            let json: serde_json::Value = serde_json::from_slice(&json).unwrap();
            for sprite in json["textures"].as_array().unwrap() {
                let sprite = sprite.as_str().unwrap();
                // The lava spark has the game's own sprite.
                let Some(sprite) = sprite.strip_prefix("thaumrust_3:") else {
                    assert_eq!(sprite, "minecraft:lava", "{id}");
                    continue;
                };
                let png = content.join(format!("textures/particle/{sprite}.png"));
                assert!(png.is_file(), "{id}: {sprite}");
            }
        }
        let mut made = Vec::new();
        groups(&mut made);
        let grouped: usize = made.iter().map(|group| group.particles.len()).sum();
        assert_eq!(grouped, TYPES.len());
    }
}
