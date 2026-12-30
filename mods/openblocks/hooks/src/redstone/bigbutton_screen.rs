//! The big button's one slot and its screen, drawn from the library's sheet as the original's.

use mod_api::*;
use ox::redstone::bigbutton_screen::{INVENTORY, SIZE, SLOT, slot_frame};

use super::bigbutton::BUTTON;
use crate::base::panel::Panel;

const MENU: &str = "openblocks:bigbutton";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(BUTTON);
    // `IInventory` with no sides of its own: a hopper reaches the slot from anywhere.
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: Some(MENU.into()),
            inputs: vec![0],
            outputs: vec![0],
            faces: std::array::from_fn(|_| vec![0]),
        },
    );
    r.block_entity_part_on_block(block, ButtonScreen);
}

struct ButtonScreen;

#[mod_api::horizon_part]
impl BlockPart for ButtonScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for ButtonScreen {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some(SLOT)],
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
            title: "openblocks.gui.bigbutton",
            frames: &[slot_frame(SLOT)],
            inventory: INVENTORY,
        };
        panel.draw(host, &mut *event.draw, event.origin);
    }
}
