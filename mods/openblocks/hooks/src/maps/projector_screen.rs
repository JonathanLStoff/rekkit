//! The projector's screen: its sheet, the slot and the two buttons that turn the map.

use mod_api::*;
use ox::maps::projector_screen::{BUTTON, BUTTONS, INVENTORY, SIZE, SLOT, VIEW, button};

use super::projector::PROJECTOR;

const SHEET: &str = "openblocks:gui/projector";
const BLACK: u32 = 0xFF00_0000;
/// The sheet's own size, and its picture of a button that turns to the left.
const SHEET_SIZE: f32 = 256.0;
const ARROWS: [f32; 2] = [176.0, 0.0];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(PROJECTOR);
    r.block_entity_part_on_block(block, ProjectorScreen);
}

struct ProjectorScreen;

#[mod_api::horizon_part]
impl BlockPart for ProjectorScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for ProjectorScreen {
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

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        button(event.at)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [left, top] = event.origin;
        let draw = &mut *event.draw;
        let [x, y, width, height] = VIEW;
        draw.fill([left + x, top + y, width, height], BLACK);
        let sheet = [0.0, 0.0, SIZE[0], SIZE[1]];
        draw.sprite(SHEET, sheet, [left, top, SIZE[0], SIZE[1]], None);
        for (at, [x, y]) in BUTTONS.into_iter().enumerate() {
            let (from, to) = (left + x, left + x + BUTTON);
            let (high, low) = (top + y, top + y + BUTTON);
            let corners = [[from, high], [from, low], [to, low], [to, high]];
            // The other button is the same picture seen in a mirror.
            let mut across = [ARROWS[0], ARROWS[0] + BUTTON].map(|edge| edge / SHEET_SIZE);
            if at == 1 {
                across.reverse();
            }
            let [begin, end] = across;
            let bottom = (ARROWS[1] + BUTTON) / SHEET_SIZE;
            let part = [[begin, 0.0], [begin, bottom], [end, bottom], [end, 0.0]];
            draw.sprite_quad(SHEET, corners, part, None);
        }
    }
}
