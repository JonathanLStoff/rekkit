//! One file for each part of the mod's behaviour. Every hook checks the `equivalent_rust_2:`
//! namespace before it acts, so no hook ever sees another mod's.

pub mod amulets;
pub mod arcana;
pub mod armour;
pub mod bags;
pub mod catalyst;
pub mod charged;
pub mod chest;
pub mod condenser;
pub mod crafting;
pub mod density;
pub mod divining;
pub mod furnaces;
pub mod harvest;
pub mod impacts;
pub mod kit;
pub mod mercurial;
pub mod morph;
pub mod net;
pub mod nova;
pub mod passive;
pub mod pay;
pub mod pedestal;
pub mod power;
pub mod projectile;
pub mod rings;
pub mod smite;
pub mod stone;
pub mod tablet;
pub mod tools;
pub mod torch;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    charged::register(r);
    furnaces::register(r);
    condenser::register(r);
    chest::register(r);
    power::register(r);
    stone::register(r);
    passive::register(r);
    tablet::register(r);
    tools::register(r);
    amulets::register(r);
    catalyst::register(r);
    nova::register(r);
    projectile::register(r);
    rings::register(r);
    torch::register(r);
    arcana::register(r);
    armour::register(r);
    bags::register(r);
    pedestal::register(r);
    density::register(r);
    divining::register(r);
    harvest::register(r);
    mercurial::register(r);
    smite::register(r);
}
