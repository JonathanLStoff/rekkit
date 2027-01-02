pub mod agebook;
pub mod decay_block;
pub mod linkbook;
pub mod linking;
pub mod liquid;
pub mod notebook;
pub mod notebook_menu;
pub mod page;
pub mod vial;
pub mod writing_desk_item;

use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    linking::register(r, agebook::ID, true);
    linking::register(r, linkbook::ID, false);
    page::register(r);
    notebook::register(r);
    writing_desk_item::register(r);
    r.item_key(vial::ID);
    r.item_key(liquid::ID);
    decay_block::register(r);
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    page::tooltip(event);
    notebook::tooltip(event);
    agebook::tooltip(event);
    linking::tooltip(event);
}
