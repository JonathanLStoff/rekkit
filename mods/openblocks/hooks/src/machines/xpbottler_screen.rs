//! The XP bottler's screen.

use mod_api::*;
use ox::machines::xpbottler::{WORK, sprites};
use ox::machines::xpbottler_gui::{GAUGE, INVENTORY, PROGRESS, SIZE, SLOTS, TABS};
use ox::redstone::bigbutton_screen::slot_frame;
use rekkit_hooks::model_box::block_box;

use super::tabs::{self, Shown, draw_arrow, draw_gauge};
use super::xpbottler::{BOTTLER, read};
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(BOTTLER);
    r.block_entity_part_on_block(block, BottlerScreen);
}

struct BottlerScreen;

#[mod_api::horizon_part]
impl BlockPart for BottlerScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for BottlerScreen {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: SLOTS.map(Some).to_vec(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        tabs::press(host, event)
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let data = tabs::data_at(host, event.pos).unwrap_or_default();
        let state = read(&data);
        let draw = &mut *event.draw;
        Panel {
            size: SIZE,
            title: "openblocks.gui.xpbottler",
            frames: &SLOTS.map(slot_frame),
            inventory: INVENTORY,
        }
        .draw(host, draw, origin);
        draw_gauge(draw, origin, GAUGE, &state.tank);
        draw_arrow(draw, origin, PROGRESS, state.progress, WORK);
        let facing = tabs::facing_at(host, event.pos);
        let faces = sprites(&facing)
            .into_iter()
            .zip(block_box([0.0; 3], [1.0; 3]));
        let shown = Shown {
            tabs: &TABS,
            width: SIZE[0],
            sets: &state.sets,
            flags: state.flags,
            block: &faces.collect::<Vec<_>>(),
            marks: true,
        };
        tabs::draw(host, draw, origin, &shown);
    }
}
