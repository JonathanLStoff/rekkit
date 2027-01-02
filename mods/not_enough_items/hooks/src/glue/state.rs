//! What the client remembers between hooks: the open container screen (from its last screen event),
//! the panel's own state, and the actions a key or click asked for, run on the next client tick.

use super::recipes::Want;
use mod_api::{ItemStack, ScreenView};
use std::collections::HashSet;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub id: String,
    pub menu: Option<String>,
    /// The container panel in GUI pixels: x, y, width, height.
    pub rect: [f32; 4],
    pub mouse: [f32; 2],
}

/// An action a hook asked for; the tick runs it with the mutable host (`recipes::show`, `net::give`).
pub enum Action {
    Show(ItemStack, Want),
    Give(ItemStack, u32),
}

/// The panel's state, kept while the container screen is open.
#[derive(Default)]
pub struct Ui {
    /// The search text as typed.
    pub search: String,
    /// Whether the search box takes the keys and the characters.
    pub focused: bool,
    /// The page shown, before wrapping.
    pub page: i64,
    /// Hide\Show (`O` with no item): the panel is not drawn and takes no clicks.
    pub panel_hidden: bool,
    /// Item ids the player hid with `O` over an item. shortcut: kept for this session only, not in the NEI config file.
    pub hidden: HashSet<String>,
    /// Whether the last left press was taken, so its release is too.
    pub press_taken: bool,
    /// The last window size in GUI pixels, from `gui_render_post`.
    pub window: [f32; 2],
    /// Cheat mode: left and right click give items instead of showing recipes.
    pub cheating: bool,
    /// The quantity field: 0 is a full stack. shortcut: only shown and changed, the copy-to-cursor click does not read it yet.
    pub quantity: u32,
    pub queue: Vec<Action>,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);
static UI: Mutex<Option<Ui>> = Mutex::new(None);

pub fn see(view: &ScreenView<'_>) {
    if let Ok(mut open) = OPEN.lock() {
        *open = Some(Open {
            id: view.id.to_string(),
            menu: view.menu.map(str::to_string),
            rect: view.rect,
            mouse: view.mouse,
        });
    }
}

/// The screen closed: the panel forgets its page and focus; the hidden flags and cheat mode stay.
pub fn close() {
    if let Ok(mut open) = OPEN.lock() {
        *open = None;
    }
    ui(|ui| {
        ui.focused = false;
        ui.page = 0;
        ui.press_taken = false;
    });
}

/// The open container screen; None over any other screen or none.
pub fn open() -> Option<Open> {
    let open = OPEN.lock().ok()?.clone()?;
    matches!(open.id.as_str(), "inventory" | "creative").then_some(open)
}

/// Runs `f` on the panel's state, created on first use.
pub fn ui<R>(f: impl FnOnce(&mut Ui) -> R) -> R {
    let mut guard = UI.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    f(guard.get_or_insert_with(Ui::default))
}

/// Takes the queued actions, oldest first.
pub fn take_queue() -> Vec<Action> {
    ui(|ui| std::mem::take(&mut ui.queue))
}
