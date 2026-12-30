//! The auto anvil's screen.

use mod_api::*;
use ox::machines::autoanvil_gui::{GAUGE, INVENTORY, MARKS, SIZE, SLOTS, TABS};
use ox::redstone::bigbutton_screen::slot_frame;

use super::autoanvil::{ANVIL, AXIS, read};
use super::autoanvil_draw::{SPRITE, faces};
use super::tabs::{self, Shown, draw_gauge, draw_piece};
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(ANVIL);
    r.block_entity_part_on_block(block, AnvilScreen);
}

struct AnvilScreen;

#[mod_api::horizon_part]
impl BlockPart for AnvilScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for AnvilScreen {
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
        let state = read(&tabs::data_at(host, event.pos).unwrap_or_default());
        let draw = &mut *event.draw;
        Panel {
            size: SIZE,
            title: "openblocks.gui.autoanvil",
            frames: &SLOTS.map(slot_frame),
            inventory: INVENTORY,
        }
        .draw(host, draw, origin);
        for mark in MARKS {
            draw_piece(draw, origin, mark);
        }
        draw_gauge(draw, origin, GAUGE, &state.tank);
        let axis = tabs::property_at(host, event.pos, AXIS);
        let faces = faces(&axis).into_iter().map(|face| (SPRITE, face));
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
