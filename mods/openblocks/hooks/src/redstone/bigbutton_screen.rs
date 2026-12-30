//! The big button's one slot and its screen, drawn from the library's sheet as the original's.

use mod_api::*;
use ox::redstone::bigbutton_screen::{
    INVENTORY, INVENTORY_LABEL, Piece, SIZE, SLOT, TITLE_Y, panel, player_slots, slot_frame,
};
use rekkit_hooks::page::LABEL;

use super::bigbutton::BUTTON;

const MENU: &str = "openblocks:bigbutton";
const SHEET: &str = "openblocks:gui/components";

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
        let (draw, origin) = (&mut *event.draw, event.origin);
        let slots = std::iter::once(SLOT).chain(player_slots(INVENTORY));
        for piece in panel(SIZE).into_iter().chain(slots.map(slot_frame)) {
            lay(draw, origin, piece);
        }
        let say = |key: &str| host.translate(key).unwrap_or_default();
        let title = say("openblocks.gui.bigbutton");
        let left = ((SIZE[0] - draw.text_width(&title)) / 2.0).floor();
        let mut text = |text: &str, [x, y]: [f32; 2]| {
            let at = [origin[0] + x, origin[1] + y];
            draw.text(text, at, 0xFF00_0000 | LABEL, false);
        };
        text(&title, [left, TITLE_Y]);
        text(&say("container.inventory"), INVENTORY_LABEL);
    }
}

fn lay(draw: &mut dyn DrawContext, origin: [f32; 2], Piece { from, to }: Piece) {
    let to = [origin[0] + to[0], origin[1] + to[1], to[2], to[3]];
    draw.sprite(SHEET, from, to, None);
}
