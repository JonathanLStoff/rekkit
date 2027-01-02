use mod_api::*;
use ox::luggage::render::{STEP, STEP_VOLUME, Steps, step_pitch};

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

pub fn roll(host: &mut dyn ServerHost, level: LevelRef) -> f32 {
    level
        .with_random(host, |random| random.next_float())
        .unwrap_or(0.5)
}
