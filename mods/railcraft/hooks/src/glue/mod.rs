//! The mod's hooks, one file for each kind of block.

mod anchors;
mod boilers;
pub mod bore;
pub mod cart_kinds;
pub mod cart_menus;
pub mod carts;
pub mod crowbar;
mod detectors;
mod engines;
mod feeder;
mod loaders;
pub mod locomotive;
pub mod loot;
mod machines;
mod mills;
mod ovens;
mod owner;
#[allow(dead_code)]
mod screens;
mod signals;
#[allow(dead_code)]
mod structures;
mod tanks;
pub mod tools;
mod tracks;
pub mod work_carts;

use mod_api::{LevelTickPostEvent, Registrar, ServerHost};

pub fn register(r: &mut dyn Registrar) {
    // Without this the engine knows neither: no tank takes them and no pipe carries them.
    for fluid in ["steam", "creosote"] {
        r.declare_fluid(fluid);
    }
    ovens::register(r);
    loaders::register(r);
    mills::register(r);
    tanks::register(r);
    tracks::register(r);
    signals::register(r);
    detectors::register(r);
    boilers::register(r);
    engines::register(r);
    locomotive::register(r);
    anchors::register(r);
    feeder::register(r);
    tools::register(r);
    cart_kinds::register(r);
    cart_menus::register(r);
}

pub fn tick(host: &mut dyn ServerHost, event: &mut LevelTickPostEvent) {
    structures::tick(host, event.level);
    tracks::tick(host, event.level);
    let loaded = carts::loaded(host, event.level);
    carts::tick(host, &loaded);
    for cart in loaded {
        locomotive::tick(host, cart);
    }
    cart_kinds::sweep(host);
    cart_menus::sweep(host);
    anchors::level_tick(host);
}

pub fn stopped() {
    structures::stopped();
    tracks::stopped();
    carts::stopped();
    cart_kinds::stopped();
    cart_menus::stopped();
    locomotive::stopped();
    anchors::stopped();
    crowbar::stopped();
}

pub fn id(name: &str) -> String {
    format!("railcraft:{name}")
}
