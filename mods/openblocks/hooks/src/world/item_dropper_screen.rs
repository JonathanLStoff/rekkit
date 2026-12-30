//! The screen of the item dropper, drawn from the library's sheet as the original's.

use mod_api::*;
use ox::redstone::bigbutton_screen::slot_frame;
use ox::world::item_dropper_screen::{INVENTORY, SIZE, slots};

use super::acts::nine_slots;
use super::item_dropper::DROPPER;
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    nine_slots(r, DROPPER);
    let block = r.block_key(DROPPER);
    r.block_entity_part_on_block(block, Slots);
}

struct Slots;

#[mod_api::horizon_part]
impl BlockPart for Slots {}

#[mod_api::horizon_part]
impl BlockEntityPart for Slots {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: slots().map(Some).to_vec(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let panel = Panel {
            size: SIZE,
            title: "openblocks.gui.itemdropper",
            frames: &slots().map(slot_frame),
            inventory: INVENTORY,
        };
        panel.draw(host, &mut *event.draw, event.origin);
    }
}
