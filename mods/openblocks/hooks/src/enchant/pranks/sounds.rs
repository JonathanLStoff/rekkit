//! The pranks for ears and eyes: a sound only the player hears, two potions, and mobs nobody sees.

use mod_api::*;
use ox::enchant::pranks::names::REACH;
use ox::enchant::pranks::sounds::{Dose, SOUNDS, Slider, VANISHED, doses, vanishes};

use super::mobs::{below, near};
use crate::enchant::registry::Actions;

pub const PRANKS: Actions = &[
    ("sound", sound),
    ("effect", effect),
    ("invisible-mobs", invisible_mobs),
];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

fn sound(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let level = player.level(&*host);
    let Some(drawn) = level.and_then(|level| below(host, level, SOUNDS.len())) else {
        return false;
    };
    let (name, slider) = SOUNDS[drawn];
    let source = match slider {
        Slider::Master => SoundSource::Master,
        Slider::Blocks => SoundSource::Blocks,
        Slider::Players => SoundSource::Players,
        Slider::Hostile => SoundSource::Hostile,
    };
    player.play_sound(host, name, source, 1.0, 1.0)
}

fn give(host: &mut dyn ServerHost, entity: EntityRef, dose: Dose) {
    if let (Some(key), Some(living)) = (host.effect_key(dose.effect), host.living(entity)) {
        let effect = ActiveEffect::new(key, dose.ticks, dose.amplifier, false, true, true);
        living.add_effect(host, &effect);
    }
}

fn effect(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let drawn = player.level(&*host).and_then(|level| {
        level.with_random(host, |random| {
            doses(|bound| random.next_int_bound(bound).unwrap_or(0))
        })
    });
    let Some(drawn) = drawn else {
        return false;
    };
    for dose in drawn {
        give(host, player.entity(), dose);
    }
    true
}

/// It worked if there was a mob at all, whether it vanished or not.
fn invisible_mobs(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let mobs = near(&*host, player, REACH);
    let Some(level) = player.level(&*host) else {
        return false;
    };
    for &mob in &mobs {
        let drawn = level.with_random(host, |random| random.next_float());
        if drawn.is_some_and(vanishes) {
            give(host, mob, VANISHED);
        }
    }
    !mobs.is_empty()
}
