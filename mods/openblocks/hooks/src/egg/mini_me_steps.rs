//! The mini me's steps: the original has no sound of its own for them, so one hears what it walks
//! on. The type's file mutes them, for the engine would take the wolf's.

use mod_api::*;
use ox::luggage::render::Steps;

/// `Entity.playStepSound`: so loud, times the block's own.
const VOLUME: f32 = 0.15;
/// So far below the feet the ground is looked for.
const UNDER: f64 = 0.2;
const SNOW: &str = "minecraft:snow";

/// Where it was, and what it has walked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Walk {
    was: Option<[f64; 3]>,
    steps: Steps,
}

pub fn tick(host: &mut dyn ServerHost, mob: EntityRef, walk: &mut Walk) -> Option<()> {
    let at = mob.position(&*host)?;
    let was = walk.was.replace(at).unwrap_or(at);
    // One that rides makes no steps.
    if mob.is_passenger(&*host) == Some(true) || mob.is_silent(&*host) == Some(true) {
        return None;
    }
    let is_heard = mob.on_ground(&*host) == Some(true) && mob.is_in_water(&*host) != Some(true);
    if !walk.steps.walk([at[0] - was[0], at[2] - was[2]], is_heard) {
        return None;
    }
    let level = mob.level(&*host)?;
    let under = [at[0], at[1] - UNDER, at[2]].map(|c| c.floor() as i32);
    let above = [under[0], under[1] + 1, under[2]];
    let snow = level.block_state(&*host, above);
    let snow = snow.filter(|state| state.block().id(&*host) == SNOW);
    let ground = snow.or_else(|| level.block_state(&*host, under))?;
    if host.block_states().is_air(ground) != Some(false) {
        return None;
    }
    let sound = host.block_states().sound(ground)?;
    let volume = sound.volume * VOLUME;
    level.play_sound(
        host,
        &sound.step,
        at,
        SoundSource::Neutral,
        volume,
        sound.pitch,
    );
    None
}
