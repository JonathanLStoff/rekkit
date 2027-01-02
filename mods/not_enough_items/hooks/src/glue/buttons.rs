//! The utility buttons over the top left of an inventory screen, in the original's order (LayoutStyleMinecraft icons,
//! LayoutManager.init:274-520): delete, creative, rain, magnet on the top row; dawn, noon, dusk, midnight and heal below;
//! then the seven save states. A button shows only when the server granted its feature and the cheat mode allows it.

pub use super::options::current;
use crate::glue::{net, state};
use mod_api::*;
use nei::cheat::{self, Feature, Mode};
use nei::config::Options;

const SIZE: f32 = 16.0;
const STEP: f32 = 18.0;
const ORIGIN: [f32; 2] = [6.0, 3.0];
const BG: u32 = 0xff_40_40_40;
const BG_HOVER: u32 = 0xff_80_80_80;
const TEXT: u32 = 0xff_ff_ff_ff;

/// A utility button: its label, its tooltip, the feature that gates it, and what a click sends.
struct Button {
    label: &'static str,
    tip: &'static str,
    feature: Feature,
    left: net::Request,
    right: Option<net::Request>,
}

const TOP: [Button; 4] = [
    Button {
        label: "DEL",
        tip: "Delete all items",
        feature: Feature::Delete,
        left: net::Request::Delete,
        right: None,
    },
    Button {
        label: "GM",
        tip: "Toggle creative mode",
        feature: Feature::Creative,
        left: net::Request::Creative,
        right: None,
    },
    Button {
        label: "RN",
        tip: "Toggle rain",
        feature: Feature::Rain,
        left: net::Request::Rain,
        right: None,
    },
    Button {
        label: "MG",
        tip: "Toggle magnet",
        feature: Feature::Magnet,
        left: net::Request::Magnet,
        right: None,
    },
];

const BELOW: [Button; 5] = [
    Button {
        label: "DW",
        tip: "Set time to dawn",
        feature: Feature::Time,
        left: net::Request::Time(0),
        right: None,
    },
    Button {
        label: "NN",
        tip: "Set time to noon",
        feature: Feature::Time,
        left: net::Request::Time(6),
        right: None,
    },
    Button {
        label: "DS",
        tip: "Set time to dusk",
        feature: Feature::Time,
        left: net::Request::Time(12),
        right: None,
    },
    Button {
        label: "MN",
        tip: "Set time to midnight",
        feature: Feature::Time,
        left: net::Request::Time(18),
        right: None,
    },
    Button {
        label: "HL",
        tip: "Heal the player",
        feature: Feature::Heal,
        left: net::Request::Heal,
        right: None,
    },
];

/// What a rectangle on the screen is.
enum Slot {
    Util(&'static Button),
    State(u8),
}

/// The buttons that show now, with their rectangles (x, y, width, height).
fn visible(options: &Options) -> Vec<([f32; 4], Slot)> {
    if !options.enable || options.hidden {
        return Vec::new();
    }
    let mode = cheat::effective_mode(options);
    let mut out = Vec::new();
    let mut place = |row: f32, col: usize, slot: Slot| {
        let rect = [
            ORIGIN[0] + STEP * col as f32,
            ORIGIN[1] + STEP * row,
            SIZE,
            SIZE,
        ];
        out.push((rect, slot));
    };
    let shows = |feature: Feature| net::allowed(feature) && cheat::shows(options, mode, feature);
    if mode == Mode::Recipe {
        return out;
    }
    for (col, button) in TOP.iter().enumerate().filter(|(_, b)| shows(b.feature)) {
        place(0.0, col, Slot::Util(button));
    }
    for (col, button) in BELOW.iter().enumerate().filter(|(_, b)| shows(b.feature)) {
        place(1.0, col, Slot::Util(button));
    }
    if shows(Feature::SaveState) {
        for index in 0..cheat::STATES {
            place(2.0, index as usize, Slot::State(index));
        }
    }
    out
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

/// Draws the buttons and the tooltip of the one under the mouse; from `gui_render_post`.
pub fn draw(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let Some(open) = state::open() else { return };
    for (rect, slot) in visible(&current(host)) {
        let hovered = inside(rect, open.mouse);
        let (label, tip) = match &slot {
            Slot::Util(button) => (button.label.to_string(), button.tip.to_string()),
            Slot::State(index) => (
                format!("{}", index + 1),
                format!("Save state {0} (right click), load state {0}", index + 1),
            ),
        };
        event.batch.fill(rect, if hovered { BG_HOVER } else { BG });
        let x = rect[0] + (rect[2] - event.batch.text_width(&label)) / 2.0;
        event.batch.text(&label, [x, rect[1] + 4.0], TEXT, false);
        if hovered {
            let _ = event
                .batch
                .gui_tooltip(&[Text::literal(tip.as_str())], open.mouse);
        }
    }
}

/// A click on one of our buttons queues its request and answers true, so the screen below does not act on it.
/// Any other click answers false. From `screen_mouse_button_pressed_pre`.
pub fn click(host: &dyn ClientHost, mouse: [f32; 2], which: u8) -> bool {
    if state::open().is_none() {
        return false;
    }
    let right = which == 1;
    for (rect, slot) in visible(&current(host)) {
        if !inside(rect, mouse) {
            continue;
        }
        match slot {
            Slot::Util(button) => {
                let pick = if right {
                    button.right
                } else {
                    Some(button.left)
                };
                if let Some(request) = pick {
                    net::queue(request);
                }
            }
            Slot::State(index) => net::queue(if right {
                net::Request::Save(index)
            } else {
                net::Request::Load(index)
            }),
        }
        return true;
    }
    false
}
