use balkons_weaponmod::flight::Blast;
use mod_api::*;

pub const DYNAMITE_BREAKS_BLOCKS: &str = "dynamite-block-damage";
pub const CANNON_BREAKS_BLOCKS: &str = "cannon-block-damage";
pub const SPEAR: &str = "spear";
pub const KNIFE: &str = "knife";
pub const JAVELIN: &str = "javelin";
pub const CAN_THROW_SPEAR: &str = "can-throw-spear";
pub const CAN_THROW_KNIFE: &str = "can-throw-knife";

const HUGE_PUFF: &str = "minecraft:explosion_emitter";

pub fn register(_: &mut dyn Registrar) {}

pub fn setting(_name: &str) -> bool {
    true
}

pub fn explode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source: EntityRef,
    blast: Blast,
    breaks_blocks: bool,
) -> bool {
    let blocks = if breaks_blocks {
        ExplosionInteraction::Block
    } else {
        ExplosionInteraction::None
    };
    let settings = ExplosionSettings {
        small_particle: Some(HUGE_PUFF.into()),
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
