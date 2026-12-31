//! The projector's screen: the map in its view, the slot, and the two buttons that turn the map.
//! How the map is looked at is the screen's alone, and begins anew with each screen.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::maps::projector_screen::{
    BUTTON, BUTTONS, INVENTORY, Look, SIZE, SLOT, Sheet, VIEW, button, outline,
};

use super::hologram::see;
use super::projector::{PROJECTOR, State, read};

const SHEET: &str = "openblocks:gui/projector";
const BLACK: u32 = 0xFF00_0000;
/// The sheet's own size, and its picture of a button that turns to the left.
const SHEET_SIZE: f32 = 256.0;
const ARROWS: [f32; 2] = [176.0, 0.0];
/// The mouse buttons that turn the map and set it back.
const RIGHT: i32 = 1;
const MIDDLE: i32 = 2;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(PROJECTOR);
    r.block_entity_part_on_block(block, ProjectorScreen);
}

/// The screen that is open here.
static OPEN: Mutex<Option<(MenuRef, Look)>> = Mutex::new(None);

fn open() -> MutexGuard<'static, Option<(MenuRef, Look)>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does something with the open projector screen, if there is one.
fn with_open(host: &dyn ClientHost, act: impl FnOnce(&mut Look)) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    if let Some((_, look)) = open().as_mut().filter(|(of, _)| *of == menu) {
        act(look);
    }
}

/// Where the player looks: yaw and pitch.
fn facing(host: &dyn ClientHost) -> [f32; 2] {
    let player = host.local_player();
    player
        .and_then(|player| player.entity().rotation(host))
        .unwrap_or_default()
}

/// The projector as this client knows it.
fn projector_at(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<State> {
    let level = host.client_session().client_level()?;
    let data = host.block_entity(level, pos?)?.data(host)?;
    Some(read(&data))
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

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [left, top] = event.origin;
        let draw = &mut *event.draw;
        let [x, y, width, height] = VIEW;
        let view = [left + x, top + y, width, height];
        draw.fill(view, BLACK);
        if draw.push_clip(view).is_ok() {
            draw_map(host, draw, event.origin, event.pos);
            let _ = draw.pop_clip();
        }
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

/// The map with its outlines. Without one the view stays black.
fn draw_map(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    [left, top]: [f32; 2],
    pos: Option<[i32; 3]>,
) -> Option<()> {
    let menu = host.screen_menu()?;
    let look = {
        let mut open = open();
        match &*open {
            Some((of, look)) if *of == menu => *look,
            _ => open.insert((menu, Look::new(facing(host)))).1,
        }
    };
    let state = projector_at(host, pos)?;
    let map = see(state.map_id)?;
    // A line is a pixel of the window wide, and a little more, so that none falls between two.
    let line = 1.25 / host.gui_scale().unwrap_or(1).max(1) as f32;
    let heights = (0..map.planes.heights.len()).map(|plane| map.planes.height(plane));
    for (height, sheet) in look.sheets(heights) {
        let corners = look.plane(state.rotation, height);
        let corners = corners.map(|[x, y]| [left + x, top + y]);
        match sheet {
            Sheet::Map(plane) => {
                draw.sprite_quad(&map.name, corners, map.planes.corners(plane), None);
            }
            Sheet::Outline(colour) => {
                for points in outline(corners, line) {
                    draw.quad(points, colour);
                }
            }
        }
    }
    Some(())
}

/// Where the mouse is on the screen.
fn mouse(screen: &ScreenView<'_>) -> [f32; 2] {
    let [x, y, ..] = screen.rect;
    [screen.mouse[0] - x, screen.mouse[1] - y]
}

/// The right button takes the map wherever the mouse is, as in the original.
pub fn screen_mouse_button_pressed_pre(
    host: &dyn ClientHost,
    event: &ScreenMouseButtonPressedPreEvent<'_>,
) {
    let at = mouse(event.screen);
    match event.button {
        RIGHT => with_open(host, |look| look.take(at)),
        MIDDLE => with_open(host, |look| look.set_back(facing(host))),
        _ => {}
    }
}

pub fn screen_mouse_dragged_pre(host: &dyn ClientHost, event: &ScreenMouseDraggedPreEvent<'_>) {
    if event.button == RIGHT {
        let at = mouse(event.screen);
        with_open(host, |look| look.drag(at));
    }
}

pub fn screen_mouse_scrolled_pre(host: &dyn ClientHost, event: &ScreenMouseScrolledPreEvent<'_>) {
    with_open(host, |look| look.wheel(event.scroll[1] as f32));
}
