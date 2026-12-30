//! The vacuum hopper's screen.

use mod_api::*;
use ox::machines::vacuumhopper_gui::{GAUGE, INVENTORY, SIZE, TABS, slots};
use ox::redstone::bigbutton_screen::slot_frame;

use super::tabs::{self, Shown, draw_gauge};
use super::vacuumhopper::{HOPPER, read};
use super::vacuumhopper_draw::{SPRITE, faces};
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(HOPPER);
    r.block_entity_part_on_block(block, HopperScreen);
}

struct HopperScreen;

#[mod_api::horizon_part]
impl BlockPart for HopperScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for HopperScreen {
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

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        tabs::press(host, event)
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let state = read(&tabs::data_at(host, event.pos).unwrap_or_default());
        let draw = &mut *event.draw;
        Panel {
            size: SIZE,
            title: "openblocks.gui.vacuumhopper",
            frames: &slots().map(slot_frame),
            inventory: INVENTORY,
        }
        .draw(host, draw, origin);
        draw_gauge(draw, origin, GAUGE, &state.tank);
        let faces = faces(&state.sets).into_iter().map(|face| (SPRITE, face));
        let shown = Shown {
            tabs: &TABS,
            width: SIZE[0],
            sets: &state.sets,
            flags: 0,
            block: &faces.collect::<Vec<_>>(),
            marks: false,
        };
        tabs::draw(host, draw, origin, &shown);
    }
}
