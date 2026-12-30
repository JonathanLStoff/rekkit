mod acts;
mod alchemy;
mod alchemy_screen;
pub(crate) mod altar;
pub(crate) mod blood_light;
pub(crate) mod bound;
pub(crate) mod bound_tools;
pub(crate) mod command;
pub(crate) mod config;
pub(crate) mod demon;
pub(crate) mod demon_placer;
pub(crate) mod demon_render;
pub(crate) mod effects;
pub(crate) mod flask;
mod fluid;
mod forge;
mod hoard;
pub(crate) mod incense;
mod lava_crystal;
pub(crate) mod loot;
pub(crate) mod meteor;
pub(crate) mod mimic;
pub(crate) mod network;
mod omega;
mod orb;
pub(crate) mod pack;
pub(crate) mod projectile;
pub(crate) mod reagent;
mod registry;
mod relay_render;
pub(crate) mod ritual;
pub(crate) mod ritual_items;
pub(crate) mod ritual_tools;
mod routing;
mod rune;
mod sacrifice;
mod schematic;
mod screens;
pub(crate) mod shard;
pub(crate) mod sigil;
pub(crate) mod sigil_holding;
mod sigils_two;
mod simple;
mod spectral;
mod spell;
mod spell_items;
mod summon;
pub(crate) mod teleposer;
mod testing;
pub(crate) mod tool;
mod village;
mod weapons;
mod worn_upgrades;

use mod_api::{ActiveEffect, PlayerRespawnedEvent, Registrar, ServerHost};

const SOUL_FRAY: &str = "blood_rust:soul_fray";
const SOUL_FRAY_TICKS: i32 = 6000;

pub fn register(r: &mut dyn Registrar) {
    acts::register(r);
    alchemy::register(r);
    alchemy_screen::register(r);
    blood_light::register(r);
    altar::register(r);
    bound::register(r);
    bound_tools::register(r);
    demon::register(r);
    demon_placer::register(r);
    effects::register(r);
    flask::register(r);
    fluid::register(r);
    forge::register(r);
    incense::register(r);
    lava_crystal::register(r);
    meteor::register(r);
    mimic::register(r);
    network::register(r);
    omega::register(r);
    pack::register(r);
    orb::register(r);
    projectile::register(r);
    reagent::register(r);
    registry::register(r);
    ritual::register(r);
    ritual_items::register(r);
    ritual_tools::register(r);
    routing::register(r);
    rune::register(r);
    screens::register(r);
    sacrifice::register(r);
    schematic::register(r);
    sigil::register(r);
    sigil_holding::register(r);
    sigils_two::register(r);
    spectral::register(r);
    spell::register(r);
    spell_items::register(r);
    summon::register(r);
    testing::register(r);
    teleposer::register(r);
    tool::register(r);
    village::register(r);
    weapons::register(r);
}

pub fn player_respawned(host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
    if !config::get().respawn_with_debuff {
        return;
    }
    let Some(key) = host.effect_key(SOUL_FRAY) else {
        return;
    };
    let Some(player) = host.player(event.player) else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let effect = ActiveEffect::new(key, SOUL_FRAY_TICKS, 0, false, true, true);
    living.add_effect(host, &effect);
}
