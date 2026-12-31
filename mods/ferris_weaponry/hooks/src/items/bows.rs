use super::{allowed, guns};
use ferris_weaponry::reload::Gun;
use mod_api::*;

const BOWS: [&str; 2] = ["crossbow", "blowgun"];
const LOADED_PROPERTY: &str = "ferris_weaponry:loaded";

pub fn register(r: &mut dyn Registrar) {
    guns::attach(r, &BOWS);
}

pub fn item_model_property(host: &dyn ClientHost, event: &mut ItemModelPropertyEvent<'_>) {
    if event.property != LOADED_PROPERTY {
        return;
    }
    let id = event.stack.item().id(host).to_string();
    if let Some(gun) = Gun::of(&id).filter(|_| allowed(&id)) {
        event.value = guns::load(gun, event.stack).is_loaded();
    }
}
