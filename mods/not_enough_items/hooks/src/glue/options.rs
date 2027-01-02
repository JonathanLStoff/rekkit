//! The options window (`GuiNEISettings`, `GuiNEIOptions`, spec section 12) over the open container, opened by the
//! "Options" button at the bottom left (`LayoutManager.init:278-288`). It lists the settings this port acts on: the ones
//! the original registers as options (`NEIClientConfig.setDefaults`) that have a behaviour here. The file is saved on every change.

use crate::glue::state;
use mod_api::*;
use nei::cheat::{self, Mode};
use nei::config::{self, Options};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const BG: u32 = 0xff_c6_c6_c6;
const BUTTON: u32 = 0xff_40_40_40;
const BUTTON_HOVER: u32 = 0xff_80_80_80;
const TEXT: u32 = 0xff_ff_ff_ff;

static OPEN: AtomicBool = AtomicBool::new(false);
static CACHE: Mutex<Option<Options>> = Mutex::new(None);

/// What a button of the window does.
#[derive(Clone, Copy)]
enum Item {
    /// `options.enable`: "NEI Enabled" or "NEI Disabled".
    Enable,
    /// `options.cheatmode`: "Recipe Mode", "Utility Mode" or "Cheat Mode".
    Cheat,
    /// Closes the window (`GuiNEIOptions`' "Done").
    Done,
}

/// The client's options, read from `config/not_enough_items/not_enough_items.json` once and kept after each change.
pub fn current(host: &dyn ClientHost) -> Options {
    let Ok(mut cache) = CACHE.lock() else {
        return Options::default();
    };
    if cache.is_none() {
        let text = ConfigPath::new(config::CLIENT_FILE)
            .ok()
            .and_then(|path| host.config_files().read(&path).ok())
            .map(|bytes| Options::parse(&String::from_utf8_lossy(&bytes)))
            .unwrap_or_default();
        *cache = Some(text);
    }
    cache.clone().unwrap_or_default()
}

/// Writes the options to the file and keeps them for `current`.
fn store(host: &dyn ClientHost, options: &Options) {
    if let Ok(path) = ConfigPath::new(config::CLIENT_FILE) {
        let _ = host
            .config_files()
            .write(&path, options.to_text().as_bytes());
    }
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some(options.clone());
    }
}

/// The "Options" button's rectangle (x, y, width, height), as LayoutStyleMinecraft places it: bottom left,
/// or 6 right and 28 from the top while NEI is off.
fn button_rect(options: &Options, window: [f32; 2]) -> [f32; 4] {
    if options.enable {
        [0.0, window[1] - 22.0, 80.0, 22.0]
    } else {
        [6.0, 28.0, 80.0, 22.0]
    }
}

/// The window's buttons (rectangle, label, item), as `GuiNEISettings.A_` and `GuiNEIOptions.A_` place them.
fn window_items(options: &Options, window: [f32; 2]) -> Vec<([f32; 4], String, Item)> {
    let (w, h) = (window[0], window[1]);
    let mode = cheat::effective_mode(options);
    let enable = if options.enable {
        "NEI Enabled"
    } else {
        "NEI Disabled"
    };
    let mode_text = match mode {
        Mode::Recipe => "Recipe Mode",
        Mode::Utility => "Utility Mode",
        Mode::Cheat => "Cheat Mode",
    };
    vec![
        (
            [w / 2.0 - 155.0, h / 6.0, 150.0, 20.0],
            enable.to_string(),
            Item::Enable,
        ),
        (
            [w / 2.0 + 5.0, h / 6.0, 150.0, 20.0],
            mode_text.to_string(),
            Item::Cheat,
        ),
        (
            [w / 2.0 - 100.0, h / 6.0 + 168.0, 200.0, 20.0],
            "Done".to_string(),
            Item::Done,
        ),
    ]
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

/// Draws the "Options" button, or the window over the container; from `gui_render_post`.
pub fn draw(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let Some(open) = state::open() else {
        OPEN.store(false, Ordering::Relaxed);
        return;
    };
    let window = state::ui(|ui| ui.window);
    let options = current(host);
    if !OPEN.load(Ordering::Relaxed) {
        let rect = button_rect(&options, window);
        let hovered = inside(rect, open.mouse);
        event
            .batch
            .fill(rect, if hovered { BUTTON_HOVER } else { BUTTON });
        let x = rect[0] + (rect[2] - event.batch.text_width("Options")) / 2.0;
        event.batch.text("Options", [x, rect[1] + 7.0], TEXT, false);
        return;
    }
    let (w, h) = (window[0], window[1]);
    event
        .batch
        .fill([w / 2.0 - 160.0, h / 6.0 - 40.0, 320.0, 236.0], BG);
    for (rect, label, _) in window_items(&options, window) {
        let hovered = inside(rect, open.mouse);
        event
            .batch
            .fill(rect, if hovered { BUTTON_HOVER } else { BUTTON });
        let x = rect[0] + (rect[2] - event.batch.text_width(&label)) / 2.0;
        event.batch.text(&label, [x, rect[1] + 6.0], TEXT, false);
    }
}

/// A key while the window is open: Escape closes it, and no key reaches the container below.
pub fn key(key: &str) -> bool {
    if !OPEN.load(Ordering::Relaxed) || state::open().is_none() {
        return false;
    }
    if key == "key.keyboard.escape" {
        OPEN.store(false, Ordering::Relaxed);
    }
    true
}

/// A click: opens the window from the "Options" button, or acts on the window's buttons. While the window is open
/// every press is taken, so the container below does not act. From `screen_mouse_button_pressed_pre`.
pub fn click(host: &dyn ClientHost, mouse: [f32; 2], which: u8) -> bool {
    if state::open().is_none() {
        OPEN.store(false, Ordering::Relaxed);
        return false;
    }
    let window = state::ui(|ui| ui.window);
    let options = current(host);
    if !OPEN.load(Ordering::Relaxed) {
        if which == 0 && inside(button_rect(&options, window), mouse) {
            OPEN.store(true, Ordering::Relaxed);
            return true;
        }
        return false;
    }
    let Some((_, _, item)) = window_items(&options, window)
        .into_iter()
        .find(|(rect, _, _)| inside(*rect, mouse))
    else {
        return true;
    };
    if which != 0 {
        return true;
    }
    let mut next = options.clone();
    match item {
        Item::Enable => next.enable = !next.enable,
        Item::Cheat => {
            // options.lockmode fixes the mode: "unable to change it ingame" (NEIClientConfig.java:84-87).
            if !(0..=2).contains(&next.lock_mode) {
                next.cheat_mode = match cheat::effective_mode(&options).next() {
                    Mode::Recipe => 0,
                    Mode::Utility => 1,
                    Mode::Cheat => 2,
                };
            }
        }
        Item::Done => {
            OPEN.store(false, Ordering::Relaxed);
            return true;
        }
    }
    store(host, &next);
    true
}
