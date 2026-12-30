//! The auto enchanting table's screen. A pulled slider shows its level at once; the table is told
//! on the next tick, for the drag itself can send nothing.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::machines::autoenchantmenttable::button;
use ox::machines::autoenchantmenttable_gui::{
    GAUGE, GREATEST, INVENTORY, SIZE, SLOTS, Slider, TABS, number_at, slider,
};
use ox::redstone::bigbutton_screen::slot_frame;
use rekkit_hooks::page::LABEL;

use super::autoenchantmenttable::{TABLE, read};
use super::autoenchantmenttable_draw::faces;
use super::tabs::{self, Shown, draw_gauge, draw_piece};
use crate::base::panel::Panel;

const TEXT: u32 = 0xFF00_0000 | LABEL;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(TABLE);
    r.block_entity_part_on_block(block, TableScreen);
}

/// The slider of the open screen.
struct Open {
    menu: MenuRef,
    pos: Option<[i32; 3]>,
    slider: Slider,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn open() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The mouse was moved with a button down.
pub fn screen_mouse_dragged_pre(host: &dyn ClientHost, event: &ScreenMouseDraggedPreEvent<'_>) {
    if event.button != 0 {
        return;
    }
    let Some(menu) = host.screen_menu() else {
        return;
    };
    if let Some(open) = open().as_mut().filter(|open| open.menu == menu) {
        let [x, y, ..] = event.screen.rect;
        let [mouse_x, mouse_y] = event.screen.mouse;
        open.slider.drag([mouse_x - x, mouse_y - y]);
    }
}

/// Tells the table at `pos` the level its slider was pulled to.
pub fn send(host: &mut dyn ClientHost, pos: [i32; 3]) {
    let level = {
        let mut open = open();
        let open = open.as_mut().filter(|open| open.pos == Some(pos));
        open.and_then(|open| Some((open.menu, open.slider.send()?)))
    };
    if let Some((menu, level)) = level
        && host.screen_menu() == Some(menu)
    {
        menu.click_button(host, button(level));
    }
}

struct TableScreen;

#[mod_api::horizon_part]
impl BlockPart for TableScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for TableScreen {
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
            title: "openblocks.gui.autoenchantmenttable",
            frames: &SLOTS.map(slot_frame),
            inventory: INVENTORY,
        }
        .draw(host, draw, origin);
        let greatest = host.translate("openblocks.gui.max_level");
        // The game reads the file's `%d` as `%s`.
        let greatest = greatest
            .unwrap_or_default()
            .replace("%s", &state.greatest.to_string());
        let at = [origin[0] + GREATEST[0], origin[1] + GREATEST[1]];
        draw.text(&greatest, at, TEXT, false);

        let level = shown_level(host, event.pos, state.target);
        for piece in slider(level) {
            draw_piece(draw, origin, piece);
        }
        let number = level.to_string();
        let [x, y] = number_at(level, draw.text_width(&number));
        draw.text(&number, [origin[0] + x, origin[1] + y], TEXT, false);

        draw_gauge(draw, origin, GAUGE, &state.tank);
        let shown = Shown {
            tabs: &TABS,
            width: SIZE[0],
            sets: &state.sets,
            flags: state.flags,
            block: &faces(event.pos),
            marks: true,
        };
        tabs::draw(host, draw, origin, &shown);
    }
}

/// What the slider of the open screen shows, of a table with this level.
fn shown_level(host: &dyn ClientHost, pos: Option<[i32; 3]>, saved: i32) -> i32 {
    let Some(menu) = host.screen_menu() else {
        return saved;
    };
    let mut open = open();
    let open = match &mut *open {
        Some(open) if open.menu == menu => open,
        other => other.insert(Open {
            menu,
            pos,
            slider: Slider::default(),
        }),
    };
    open.slider.follow(saved);
    open.slider.shown()
}
