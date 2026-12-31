use super::bees::bee_of;
use fo::bees::effects::{PUFF_EVERY, Puff, puffs};
use fo::bees::housing::{Housing, QUEEN};
use fo::bees::{Caste, Modifier};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::Game;
use std::sync::OnceLock;

struct Keys {
    dust: ParticleKey,
    snow: ParticleKey,
    ember: ParticleKey,
    swirl: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        dust: r.particle_key("minecraft:dust"),
        snow: r.particle_key("minecraft:snowflake"),
        ember: r.particle_key("minecraft:lava"),
        swirl: r.particle_key("minecraft:entity_effect"),
    });
}

fn shade(rgb: u32) -> [f32; 3] {
    [16, 8, 0].map(|bits| (rgb >> bits & 255) as f32 / 255.0)
}

pub fn show(
    game: &mut Game,
    state: &Housing,
    modifier: &Modifier,
    centre: [f64; 3],
    reach: f64,
    rng: &mut XorShift64,
) {
    let clock = game.game_time();
    if clock % PUFF_EVERY != 0 || !state.troubles.is_empty() {
        return;
    }
    let queen = state
        .slots
        .get(QUEEN)
        .and_then(|item| bee_of(item.as_ref()?));
    let (Some((Caste::Queen, bee)), Some(keys)) = (queen, KEYS.get()) else {
        return;
    };
    for (puff, at) in puffs(&bee, modifier, centre, reach, clock, rng) {
        let look = match puff {
            Puff::Swarm(colour) => ParticleOptions::dust(keys.dust, shade(colour), 0.5),
            Puff::Pollen => ParticleOptions::dust(keys.dust, [1.0, 0.85, 0.1], 0.4),
            Puff::Snow => ParticleOptions::simple(keys.snow),
            Puff::Ember => ParticleOptions::simple(keys.ember),
            Puff::Swirl(colour) => {
                let [r, g, b] = shade(colour);
                ParticleOptions::colored(keys.swirl, [r, g, b, 1.0])
            }
        };
        game.level
            .send_particles(game.host, &look, None, at, [0.0; 3], 0.0, 1);
    }
}
