use mod_api::*;
use std::sync::{Arc, OnceLock};

pub const LINK: &str = "mystcraft:link";

static KEY: OnceLock<ParticleKey> = OnceLock::new();

pub fn options() -> Option<ParticleOptions> {
    KEY.get().map(|key| ParticleOptions::simple(*key))
}

pub fn register(r: &mut dyn Registrar) {
    KEY.get_or_init(|| r.particle_key(LINK));
}

struct Drift;

impl ParticleProvider for Drift {
    fn tick(&self, particle: &mut ModParticle) {
        for axis in 0..3 {
            particle.position[axis] += particle.velocity[axis];
        }
        particle.velocity = particle.velocity.map(|v| v * 0.96);
        particle.velocity[1] += 0.001;
        let grow = (particle.age as f32 / particle.lifetime as f32 * 32.0).clamp(0.0, 1.0);
        particle.size = (particle.state[0] * 0.25) as f32 * grow;
        particle.rgba[3] = 1.0 - particle.age as f32 / particle.lifetime as f32;
    }
}

pub fn register_providers(event: &mut RegisterParticleProvidersEvent<'_>) {
    event.providers.register(LINK.into(), Arc::new(Drift));
}
