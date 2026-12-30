//! Its steps are heard (`EntityLuggage.playStepSound`). The type's file mutes the game's own: a
//! step sound there has one pitch only.

use mod_api::*;
use ox::luggage::render::{STEP, STEP_VOLUME, Steps, step_pitch};

/// One tick in which it went `way`.
pub fn walk(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    level: LevelRef,
    at: [f64; 3],
    way: [f64; 2],
    steps: &mut Steps,
) {
    let heard = entity.on_ground(&*host) == Some(true) && entity.is_in_water(&*host) != Some(true);
    if steps.walk(way, heard) {
        let pitch = step_pitch(roll(host, level));
        level.play_sound(host, STEP, at, SoundSource::Neutral, STEP_VOLUME, pitch);
    }
}

/// 0 to 1, from the level's own random.
pub fn roll(host: &mut dyn ServerHost, level: LevelRef) -> f32 {
    level
        .with_random(host, |random| random.next_float())
        .unwrap_or(0.5)
}
