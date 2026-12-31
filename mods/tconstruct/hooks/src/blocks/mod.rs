pub(crate) mod barricade;
pub(crate) mod landmine;
pub(crate) mod landmine_menu;
mod punji;
pub(crate) mod rack;
pub(crate) mod rail;
mod slime_bounce;
mod slime_channel;
mod slime_pad;
pub(crate) mod slime_tnt;
pub(crate) mod speed;
pub(crate) mod thin;
pub(crate) mod variant_item;

use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    barricade::register(r);
    punji::register(r);
    slime_pad::register(r);
    slime_bounce::register(r);
    slime_channel::register(r);
    landmine::register(r);
    slime_tnt::register(r);
    rack::register(r);
    variant_item::register(r);
}
