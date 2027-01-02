use crate::items::settings::settings;
use ferris_weaponry::flight::Blast;
use ferris_weaponry::settings::Switch;
use mod_api::*;

pub const DYNAMITE_BREAKS_BLOCKS: &str = "dynamite-block-damage";
pub const CANNON_BREAKS_BLOCKS: &str = "cannon-block-damage";
pub const SPEAR: &str = "spear";
pub const KNIFE: &str = "knife";
pub const JAVELIN: &str = "javelin";
pub const CAN_THROW_SPEAR: &str = "can-throw-spear";
pub const CAN_THROW_KNIFE: &str = "can-throw-knife";

const HUGE_PUFF: &str = "minecraft:explosion_emitter";
const SMALL_PUFF: &str = "minecraft:poof";

pub fn register(_: &mut dyn Registrar) {}

pub fn setting(name: &str) -> bool {
    let switch = Switch::ALL.into_iter().find(|switch| switch.key() == name);
    switch.is_none_or(|switch| settings().on(switch))
}

pub fn explode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source: EntityRef,
    blast: Blast,
    breaks_blocks: bool,
) -> bool {
    burst(host, level, source, blast, breaks_blocks, HUGE_PUFF)
}

pub fn smash(host: &mut dyn ServerHost, level: LevelRef, source: EntityRef, blast: Blast) -> bool {
    burst(host, level, source, blast, false, SMALL_PUFF)
}

fn burst(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source: EntityRef,
    blast: Blast,
    breaks_blocks: bool,
    centre: &str,
) -> bool {
    let blocks = if breaks_blocks {
        ExplosionInteraction::Block
    } else {
        ExplosionInteraction::None
    };
    let settings = ExplosionSettings {
        small_particle: Some(centre.into()),
        ..ExplosionSettings::default()
    };
    let power = blast.power as f32;
    match level.explode(host, Some(source), blast.at, power, false, blocks, settings) {
        Ok(()) => true,
        Err(ExplodeError::Unavailable | ExplodeError::InvalidBlast) => false,
        Err(error) => {
            log::error!("no explosion at {:?}: {error:?}", blast.at);
            false
        }
    }
}
