//! The sensor controller's screen: its pages Help, Info and Sensors, and its buttons.
//!
//! What it shows comes from the menu's data slots and the client's copy of the block entity. A
//! press goes to the server as a menu button, which checks it again (`controller::menu_button`).

use mod_api::*;
use rekkit_hooks::machine;
use std::sync::{Mutex, PoisonError};

use crate::controller::{
    self, CARD_THERE, CHANNEL, DECODE, ENCODE, NEW, OWNER_KNOWN, SENSOR_NAMES, SET_OWNER,
    SHOWN_BUTTON,
};
use crate::sensor_screen::{self, HELP, RIGHT, TEXT};

const CONTROLLER_ID: &str = "ccsensors:sensor_controller";
const TEXTURE: &str = "ccsensors:gui/sensor_controller";
const SLOTS: [[f32; 2]; 1] = [[10.0, 186.0]];
const BUTTON_SIZE: [f32; 2] = [80.0, 20.0];
/// New, Decode and Encode share it: at most one of them shows.
const CHANNEL_BUTTON: [f32; 2] = [76.0, 186.0];
const SET_OWNER_BUTTON: [f32; 2] = [166.0, 186.0];
const PAGES: [&str; 3] = ["Help", "Info", "Sensors"];

/// One opening of the screen.
struct View {
    place: [i32; 3],
    /// The index in [`PAGES`].
    page: usize,
    /// SetOwner works once an opening.
    owner_set: bool,
}

static OPEN: Mutex<Option<View>> = Mutex::new(None);

/// Follows the screen as it opens and closes, and runs `f` on its view while it is open.
fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut View) -> R) -> Option<R> {
    let place = sensor_screen::open_place(host, CONTROLLER_ID);
    let mut view = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    if view.as_ref().map(|view| view.place) != place {
        *view = place.map(|place| View {
            place,
            page: 0,
            owner_set: false,
        });
    }
    view.as_mut().map(f)
}

/// Notices a closed screen, so that the same controller opens anew.
pub fn client_tick(host: &dyn ClientHost) {
    with(host, |_| ());
}

pub fn screen() -> Screen {
    sensor_screen::layout(&SLOTS)
}

/// A key on the screen; true when the screen took it.
pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    let step = match key {
        "key.keyboard.up" => PAGES.len() - 1,
        "key.keyboard.down" => 1,
        _ => return false,
    };
    with(host, |view| view.page = (view.page + step) % PAGES.len()).is_some()
}

/// The menu button under the mouse, if it is there and live.
pub fn click(host: &dyn ClientHost, event: &ScreenClickEvent<'_>) -> Option<i32> {
    if event.right {
        return None;
    }
    if over(CHANNEL_BUTTON, event.at) {
        return Some(value(event.data, SHOWN_BUTTON)).filter(|&button| button > 0);
    }
    if !over(SET_OWNER_BUTTON, event.at) {
        return None;
    }
    let owner = owner(&synced(host)?);
    with(host, |view| {
        let live = may_set_owner(host, view, event.data, owner.as_deref());
        view.owner_set |= live;
        live.then_some(SET_OWNER)
    })?
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    sensor_screen::page(host, event, TEXTURE, SLOTS.len());
    let synced = synced(host).unwrap_or_default();
    with(host, |view| paint(host, event, view, &synced));
}

fn paint(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>, view: &View, synced: &Compound) {
    // A channel is a number with a decimal, as in the original.
    let channel = match value(event.data, CHANNEL) {
        0 => None,
        channel => Some(format!("{channel}.0")),
    };
    let title = if value(event.data, CARD_THERE) > 0 {
        let channel = channel.as_deref().unwrap_or("-1.0");
        format!("Sensor Controller (Channel:{channel})")
    } else {
        "Sensor Controller".to_owned()
    };
    sensor_screen::centred(event, &title, 12.0);
    sensor_screen::list(event, &PAGES, view.page);

    let owner = owner(synced);
    let sensors: Vec<String> = machine::get(synced, SENSOR_NAMES).unwrap_or_default();
    let rows = match view.page {
        0 => HELP.map(str::to_owned).to_vec(),
        1 => vec![
            format!("Connected Sensors:{}", sensors.len()),
            format!("Owner:{}", owner.as_deref().unwrap_or_default()),
            format!("Channel:{}", channel.as_deref().unwrap_or("Not Set")),
        ],
        _ if sensors.is_empty() => vec!["No connected Sensors".to_owned()],
        _ => different(sensors),
    };
    for (row, line) in rows.iter().enumerate() {
        sensor_screen::text(event, RIGHT, row, line, TEXT);
    }

    let label = match value(event.data, SHOWN_BUTTON) {
        NEW => Some("New"),
        DECODE => Some("Decode"),
        ENCODE => Some("Encode"),
        _ => None,
    };
    if let Some(label) = label {
        button(host, event, CHANNEL_BUTTON, label, true);
    }
    let live = may_set_owner(host, view, event.data, owner.as_deref());
    button(host, event, SET_OWNER_BUTTON, "SetOwner", live);
}

/// One of the game's own buttons, lit under the mouse while it is live.
fn button(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    [x, y]: [f32; 2],
    label: &str,
    live: bool,
) {
    let [left, top] = event.origin;
    let [mouse_x, mouse_y] = host.cursor();
    let lit = live && over([x, y], [mouse_x - left, mouse_y - top]);
    let [width, height] = BUTTON_SIZE;
    let place = [left + x, top + y, width, height];
    // Only a deeply nested label is refused.
    let _ = event
        .draw
        .widget_button(place, &Text::literal(label), live, lit);
}

/// Whether `at`, from the screen's top left, is on the button at `button`.
fn over([left, top]: [f32; 2], [x, y]: [f32; 2]) -> bool {
    (left..left + BUTTON_SIZE[0]).contains(&x) && (top..top + BUTTON_SIZE[1]).contains(&y)
}

/// A data slot of the menu; 0 until the server's first values arrive.
fn value(data: &[i32], slot: usize) -> i32 {
    data.get(slot).copied().unwrap_or(0)
}

/// The client's copy of the open controller's data.
fn synced(host: &dyn ClientHost) -> Option<Compound> {
    let place = sensor_screen::open_place(host, CONTROLLER_ID)?;
    let level = host.client_session().client_level()?;
    host.block_entity(level, place)?.data(host)
}

fn owner(synced: &Compound) -> Option<String> {
    controller::saved(synced).owner().map(str::to_owned)
}

/// Whether SetOwner is live: for the player who placed the controller, until it is pressed.
fn may_set_owner(host: &dyn ClientHost, view: &View, data: &[i32], owner: Option<&str>) -> bool {
    let player = host.local_player().and_then(|player| player.name(host));
    !view.owner_set
        && value(data, OWNER_KNOWN) > 0
        && player.is_some()
        && player.as_deref() == owner
}

/// Of sensors with one name only the first is listed, as a program sees them.
fn different(names: Vec<String>) -> Vec<String> {
    let mut listed: Vec<String> = Vec::new();
    for name in names {
        if !listed.contains(&name) {
            listed.push(name);
        }
    }
    listed
}
