//! The sprinkler's screen: its nine slots.

use mod_api::*;
use ox::machines::sprinkler_gui::{INVENTORY, SIZE, slots};
use ox::redstone::bigbutton_screen::slot_frame;

use super::sprinkler::SPRINKLER;
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(SPRINKLER);
    r.block_entity_part_on_block(block, SprinklerScreen);
}

struct SprinklerScreen;

#[mod_api::horizon_part]
impl BlockPart for SprinklerScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for SprinklerScreen {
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
        let origin = event.origin;
        Panel {
            size: SIZE,
            title: "openblocks.gui.sprinkler",
            frames: &slots().map(slot_frame),
            inventory: INVENTORY,
        }
        .draw(host, &mut *event.draw, origin);
    }
}
