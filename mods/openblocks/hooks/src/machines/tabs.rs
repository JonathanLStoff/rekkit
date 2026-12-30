//! The parts the machines' screens share, drawn: the tabs with their side selectors, the tank's
//! gauge and the progress arrow. Only one screen is open at a time, and what of it only its
//! player sees is kept here.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::machines::sides::{SideConfig, bits, flag, from_bits};
use ox::machines::tabs::{
    ARROW_SHEET, ARROW_SIZE, CHECKBOX, CHECKBOX_SHEET, CUBE, GAUGE_BORDER, GAUGE_SIZE, ICON, Tab,
    Tabs, arrow_width, gauge_fluid,
};
use ox::machines::trackball::{SCALE, Trackball, corners};
use ox::redstone::bigbutton_screen::Piece;
use ox::xp::tank_fluid::FluidTank;
use rekkit_hooks::model_box::Quad;
use rekkit_hooks::page::LABEL;

const SHEET: &str = "openblocks:gui/components";
const XP_JUICE: &str = "openblocks:block/xpjuicestill";
const RIGHT: i32 = 1;
const MIDDLE: i32 = 2;
/// Over a side: the one under the mouse, and the chosen ones.
const UNDER_MOUSE: u32 = 0x4044_4444;
const CHOSEN: u32 = 0x40CC_0000;

struct Open {
    menu: MenuRef,
    tabs: Tabs,
    mouse: [f32; 2],
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn open() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does something with the open machine screen; None if there is none.
fn with_open<R>(host: &dyn ClientHost, act: impl FnOnce(&mut Open) -> R) -> Option<R> {
    let menu = host.screen_menu()?;
    let mut open = open();
    open.as_mut().filter(|open| open.menu == menu).map(act)
}

/// The machine a screen is of: what its tabs show.
pub struct Shown<'a> {
    pub tabs: &'static [Tab],
    /// The screen's width.
    pub width: f32,
    /// The sides of each tab.
    pub sets: &'a [SideConfig],
    pub flags: u8,
    /// The block as it stands in the world, in blocks from its low corner.
    pub block: &'a [(&'a str, Quad)],
    /// Whether the chosen sides are painted red; the vacuum hopper shows its valves instead.
    pub marks: bool,
}

/// Draws the tabs; called last of the screen's own drawing.
pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    shown: &Shown<'_>,
) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let mut open = open();
    let open = match &mut *open {
        Some(open) if open.menu == menu => open,
        other => other.insert(Open {
            menu,
            tabs: Tabs::new(shown.tabs, shown.width, look(host)),
            mouse: [f32::MIN; 2],
        }),
    };
    open.tabs.grow();
    let at = |[x, y, w, h]: [f32; 4]| [origin[0] + x, origin[1] + y, w, h];
    for (tab, [x, y, w, h]) in open.tabs.places() {
        for Piece { from, to } in tab_box([w, h]) {
            let to = at([x + to[0], y + to[1], to[2], to[3]]);
            draw.sprite(SHEET, from, to, Some(0xFF00_0000 | tab.colour));
        }
        if let Some(icon) = icon(host, tab) {
            let [left, top, ..] = at([x + ICON[0], y + ICON[1], 0.0, 0.0]);
            draw.item_stack(&icon, [left, top], 16.0);
        }
    }
    let Some((i, tab, [x, y], ball)) = open.tabs.open() else {
        return;
    };
    let text = host.translate(tab.label).unwrap_or_default();
    let [left, top] = tab.label_at();
    let place = [origin[0] + x + left, origin[1] + y + top];
    draw.text(&text, place, 0xFF00_0000 | LABEL, false);
    if let Some(number) = tab.flag {
        let [u, v] = CHECKBOX_SHEET[usize::from(flag(shown.flags, number))];
        let [left, top, w, h] = CHECKBOX;
        draw.sprite(SHEET, [u, v, w, h], at([x + left, y + top, w, h]), None);
    }
    let [left, top, w, h] = CUBE;
    let place = at([x + left, y + top, w, h]);
    let chosen = shown.sets.get(i).filter(|_| shown.marks);
    let chosen = chosen.cloned().unwrap_or_default();
    let hovered = open
        .tabs
        .side_at(open.mouse)
        .map_or(0, |side| 1 << side as u8);
    draw_cube(draw, place, ball, shown.block, bits(&chosen), hovered);
}

fn look(host: &dyn ClientHost) -> [f32; 2] {
    let player = host.local_player().map(|player| player.entity());
    player
        .and_then(|player| player.rotation(host))
        .unwrap_or_default()
}

fn icon(host: &dyn ClientHost, tab: &Tab) -> Option<ItemStack> {
    let mut icon = ItemStack::of(host.item_key(&Identifier::parse(tab.icon).ok()?)?);
    if tab.shines {
        let mut change = Compound::default();
        change.insert("minecraft:enchantment_glint_override".into(), Tag::Byte(1));
        icon.apply_components(&change).ok()?;
    }
    Some(icon)
}

/// `BoxRenderer(0, 5)` without its left edge and corners.
fn tab_box([w, h]: [f32; 2]) -> [Piece; 6] {
    let [fill, top, foot, _, right, _, high, _, low] =
        ox::redstone::bigbutton_screen::panel([w, h]);
    [fill, top, foot, right, high, low]
}

/// The block in the box `place`, turned as `ball` is, with the sides of two sets painted over.
fn draw_cube(
    draw: &mut dyn DrawContext,
    place: [f32; 4],
    ball: &Trackball,
    block: &[(&str, Quad)],
    chosen: u8,
    hovered: u8,
) {
    let [x, y, w, h] = place;
    let place = [x, y, x + w, y + h];
    // An unturned scene is seen from the north.
    let seen = |point: [f32; 3]| {
        let [x, y, z] = ball.seen(point);
        [-x, y, -z]
    };
    let view = SceneView::new([0.0; 3], 0.0, 0.0, SCALE as f32);
    let nothing = Scene::new(Vec::new());
    let quads: Vec<_> = block
        .iter()
        .map(|(sprite, (corners, [left, top, right, bottom]))| {
            let corners = corners.map(|corner| seen(corner.map(|v| v - 0.5)));
            let uv = [
                [*left, *top],
                [*left, *bottom],
                [*right, *bottom],
                [*right, *top],
            ];
            let uv = uv.map(|uv| uv.map(|v| (v / 16.0).clamp(0.0, 1.0)));
            SceneTexturedQuad::new(*sprite, corners, uv, 0xFFFF_FFFF)
        })
        .collect();
    if let Err(error) = draw.draw_scene_with_quads(place, &nothing, view, &quads) {
        log::error!("a side selector shows no block: {error:?}");
    }
    let mut over = Vec::new();
    for (sides, colour) in [(hovered, UNDER_MOUSE), (chosen, CHOSEN)] {
        let sides = from_bits(sides);
        for side in super::sides::Side::ALL {
            if ox::machines::sides::has(&sides, side) && ball.faces_us(side) {
                let corners = corners(side).map(seen);
                over.push(SceneOverlay::quad(
                    corners,
                    colour,
                    SceneDepth::ThroughWalls,
                ));
            }
        }
    }
    if over.is_empty() {
        return;
    }
    if let Err(error) = draw.draw_scene_with_overlays(place, &nothing, view, &over) {
        log::error!("a side selector shows no sides: {error:?}");
    }
}

/// The gauge of a tank at `at` on the screen.
pub fn draw_gauge(draw: &mut dyn DrawContext, origin: [f32; 2], at: [f32; 2], tank: &FluidTank) {
    // `BoxRenderer(0, 0)`: the panel's sheet, five higher.
    for Piece { from, to } in ox::redstone::bigbutton_screen::panel(GAUGE_SIZE) {
        let from = [from[0], from[1] - 5.0, from[2], from[3]];
        let to = [
            origin[0] + at[0] + to[0],
            origin[1] + at[1] + to[1],
            to[2],
            to[3],
        ];
        draw.sprite(SHEET, from, to, Some(0xFF00_0000 | GAUGE_BORDER));
    }
    // Its machines hold XP liquid only.
    if let Some([x, y, w, h]) = gauge_fluid(at, tank.amount_mb(), tank.capacity_mb) {
        let to = [origin[0] + x, origin[1] + y, w, h];
        // The whole sprite, however high the fluid stands.
        draw.sprite(XP_JUICE, [0.0, 0.0, 16.0, 16.0], to, None);
    }
}

pub fn draw_arrow(
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    at: [f32; 2],
    progress: i32,
    most: i32,
) {
    let [w, h] = ARROW_SIZE;
    for (width, [u, v]) in [w, arrow_width(progress, most)]
        .into_iter()
        .zip(ARROW_SHEET)
    {
        if width > 0.0 {
            let to = [origin[0] + at[0], origin[1] + at[1], width, h];
            draw.sprite(SHEET, [u, v, width, h], to, None);
        }
    }
}

/// `screen_click` of a machine: the button to send, None where no tab is.
pub fn press(host: &dyn ClientHost, event: &ScreenClickEvent<'_>) -> Option<i32> {
    with_open(host, |open| open.tabs.press(event.at, !event.right))?
}

fn at_screen(screen: &ScreenView<'_>) -> [f32; 2] {
    let [x, y, ..] = screen.rect;
    let [mouse_x, mouse_y] = screen.mouse;
    [mouse_x - x, mouse_y - y]
}

/// The mouse as it is after a picture, for the next one.
pub fn screen_render_post(host: &dyn ClientHost, event: &ScreenRenderPostEvent<'_>) {
    with_open(host, |open| open.mouse = at_screen(event.screen));
}

pub fn screen_mouse_button_pressed_pre(
    host: &dyn ClientHost,
    event: &ScreenMouseButtonPressedPreEvent<'_>,
) {
    let at = at_screen(event.screen);
    with_open(host, |open| match event.button {
        RIGHT => open.tabs.grab(at),
        MIDDLE => open.tabs.turn_back(),
        _ => {}
    });
}

pub fn screen_mouse_dragged_pre(host: &dyn ClientHost, event: &ScreenMouseDraggedPreEvent<'_>) {
    if event.button == RIGHT {
        with_open(host, |open| open.tabs.drag(at_screen(event.screen)));
    }
}

/// The saved data of the machine at `pos`, as this client knows it.
pub fn data_at(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Compound> {
    let level = host.client_session().client_level()?;
    host.block_entity(level, pos?)?.data(host)
}

/// Where the block at `pos` faces, empty where it does not say.
pub fn facing_at(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> String {
    property_at(host, pos, "facing")
}

/// A property of the block at `pos`, empty where it has none.
pub fn property_at(host: &dyn ClientHost, pos: Option<[i32; 3]>, name: &str) -> String {
    let level = host.client_session().client_level();
    let state = level
        .zip(pos)
        .and_then(|(level, pos)| level.block_state(host, pos));
    let states = host.block_states();
    let value = state.and_then(|state| state.property(&states, name).ok().flatten());
    value.map(|value| value.to_string()).unwrap_or_default()
}

/// A piece of the library's sheet on the screen.
pub fn draw_piece(draw: &mut dyn DrawContext, origin: [f32; 2], Piece { from, to }: Piece) {
    let to = [origin[0] + to[0], origin[1] + to[1], to[2], to[3]];
    draw.sprite(SHEET, from, to, None);
}
