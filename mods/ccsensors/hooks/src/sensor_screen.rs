//! The remote sensor's screen: its probes, targets and reading, and the box its name is typed in.
//!
//! What is chosen lives here, for one opening of the screen; every choice goes to the server
//! (`sensor::answer`), which does it and tells the player what came of it.

use mod_api::client::widgets::{Outcome, TextField, WidgetId, Widgets};
use mod_api::*;
use rekkit_hooks::page::Page;
use sensors::calls::parse_target;
use sensors::cards::{Kind, SENSOR_MODULE_SLOT};
use sensors::modules::{self, Module};
use sensors::sensor::{NAME_LIMIT, SENSOR_ID};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::sensor::{self, Ask, Asked, Tell, Told};

const TEXTURE: &str = "ccsensors:gui/remote_sensor";
const SIZE: [f32; 2] = [256.0, 256.0];
const HOTBAR: [f32; 2] = [48.0, 220.0];
/// The slots of the main inventory in a menu, after the block's own: these screens have none.
const MAIN: usize = 27;
const SLOTS: [[f32; 2]; 2] = [[36.0, 186.0], [10.0, 186.0]];

/// The colour of lines and of the chosen row's bar.
const LINE: u32 = 0xFF8A_E699;
pub(crate) const TEXT: u32 = 0x2D_8F32;
const CHOSEN: u32 = 0x1C_4D1D;

const NAME_BOX: [f32; 4] = [70.0, 186.0, 100.0, 16.0];
const LIST: [f32; 2] = [10.0, 40.0];
pub(crate) const RIGHT: [f32; 2] = [110.0, 40.0];
const ROW: f32 = 12.0;
/// Both lists show one row more: the original counts from 0.
const MAX_ROWS: usize = 10;
pub(crate) const HELP: [&str; 8] = [
    "Console Help",
    "------------",
    "UP/DOWN",
    "Select probe",
    "RIGHT/LEFT",
    "Switch target",
    "PGUP/PGDOWN",
    "Scroll results",
];

/// One opening of the screen.
struct View {
    place: [i32; 3],
    /// The last module card that was in the slot: its list stays when the card is taken out.
    module: Option<&'static Module>,
    /// The original starts at the first probe, whichever the sensor has.
    probe: usize,
    /// The first probe shown.
    top: usize,
    /// `None` until the server looked for the chosen probe's.
    targets: Option<Vec<String>>,
    target: Option<usize>,
    reading: Vec<String>,
    /// How many rows of the reading are scrolled away; as in the original, the next one keeps it.
    passed: usize,
    help: bool,
    widgets: Widgets,
    name: WidgetId,
}

struct Open {
    view: Option<View>,
    /// What to ask at the next tick: the drawing and key hooks cannot send.
    asked: Vec<Asked>,
}

static OPEN: Mutex<Open> = Mutex::new(Open {
    view: None,
    asked: Vec::new(),
});

fn open() -> MutexGuard<'static, Open> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

impl View {
    fn new(place: [i32; 3]) -> Self {
        let mut widgets = Widgets::new();
        let name = widgets.add_text_field(TextField::new(NAME_BOX, NAME_LIMIT));
        Self {
            place,
            module: None,
            probe: 0,
            top: 0,
            targets: None,
            target: None,
            reading: Vec::new(),
            passed: 0,
            help: true,
            widgets,
            name,
        }
    }

    fn typed_name(&self) -> &str {
        self.widgets
            .text_field(self.name)
            .map_or("", TextField::value)
    }

    fn probes(&self) -> &'static [&'static str] {
        self.module
            .map_or(&["No card in slot"], |module| module.names)
    }

    /// Another module: the original keeps the row of the old one's list, and stops when the new
    /// list is shorter.
    fn insert(&mut self, module: &'static Module) {
        if self.module.is_none_or(|old| !std::ptr::eq(old, module)) {
            self.module = Some(module);
            self.probe = 0;
            self.top = 0;
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.targets = None;
        self.target = None;
        self.reading.clear();
    }

    /// One probe up or down, round the ends.
    fn choose_probe(&mut self, down: bool) -> Option<Ask> {
        let count = self.probes().len().max(1);
        self.probe = (self.probe + if down { 1 } else { count - 1 }) % count;
        let round_up = !down && self.probe + 1 == count;
        if self.probe < MAX_ROWS && (!down || self.probe == 0) {
            self.top = 0;
        } else if round_up || (down && self.probe > MAX_ROWS) {
            self.top = self.probe - MAX_ROWS;
        }
        self.forget();
        self.module?;
        Some(Ask::Probe(u8::try_from(self.probe).ok()?))
    }

    /// The next target or the one before; stops at both ends.
    fn choose_target(&mut self, next: bool) -> Option<Ask> {
        let index = match (self.target, next) {
            (None, true) => 0,
            (Some(now), true) => now + 1,
            (now, false) => now?.checked_sub(1)?,
        };
        let target = self.targets.as_ref()?.get(index)?;
        self.target = Some(index);
        Some(Ask::Target(target.clone()))
    }

    /// The original counts two for each row passed, so the last rows of a long reading are never
    /// reached, and one that just fits still moves.
    fn page_down(&mut self) {
        if self.passed * 2 + MAX_ROWS < self.reading.len() {
            self.passed += 1;
        }
    }

    fn chosen_target(&self) -> Option<&str> {
        let target = self.targets.as_ref()?.get(self.target?)?;
        Some(target)
    }
}

/// The block of type `id` whose screen is open on this client.
pub(crate) fn open_place(host: &dyn ClientHost, id: &str) -> Option<[i32; 3]> {
    let kind = host.screen_menu()?.kind(host)??;
    host.screen_pos().filter(|_| kind == id)
}

/// Follows the screen as it opens and closes, and runs `f` on its view while it is open.
fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut View) -> R) -> Option<R> {
    let place = open_place(host, SENSOR_ID);
    let mut open = open();
    let Open { view, asked } = &mut *open;
    if view.as_ref().map(|view| view.place) != place {
        if let Some(closed) = view.take() {
            let name = closed.typed_name().trim();
            if !name.is_empty() {
                asked.push(Asked {
                    place: closed.place.into(),
                    what: Ask::Name(name.to_owned()),
                });
            }
        }
        if let Some(place) = place {
            *view = Some(View::new(place));
            asked.push(Asked {
                place: place.into(),
                what: Ask::Open,
            });
        }
    }
    view.as_mut().map(f)
}

pub fn client_tick(host: &mut dyn ClientHost) {
    with(host, |_| ());
    let asked = std::mem::take(&mut open().asked);
    for asked in &asked {
        sensor::ask(host, asked);
    }
}

/// The server's answer; one that came too late, for another choice or screen, is dropped.
pub fn told(told: &Told) {
    let mut open = open();
    let Some(view) = open
        .view
        .as_mut()
        .filter(|view| told.place == view.place.into())
    else {
        return;
    };
    match &told.what {
        Tell::Name(name) => {
            if view.typed_name().is_empty()
                && let Some(field) = view.widgets.text_field_mut(view.name)
            {
                field.set_value(name);
            }
        }
        Tell::Targets { probe, found } => {
            if usize::from(*probe) == view.probe && view.target.is_none() {
                view.targets = Some(found.clone());
            }
        }
        Tell::Reading { target, rows } => {
            if view.chosen_target() == Some(target) {
                view.reading.clone_from(rows);
            }
        }
    }
}

/// A press beside the slots, at `at` from the screen's top left: in the name box it gives that the
/// keys, elsewhere it takes them away.
pub fn click(host: &dyn ClientHost, at: [f32; 2]) {
    with(host, |view| {
        // The box is where it was last drawn.
        let Some(field) = view.widgets.text_field(view.name) else {
            return;
        };
        let at = [0, 1].map(|axis| at[axis] - NAME_BOX[axis] + field.rect[axis]);
        view.widgets.mouse_pressed(host, at, 0, 0);
    });
}

/// A key on the screen; true when the screen took it. The name box keeps every key while it has
/// them, so Escape and the inventory key do not close the screen.
pub fn key(host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    let taken = with(host, |view| {
        if view.widgets.focused().is_some() {
            if let Outcome::Submitted(_) = view.widgets.key_pressed(host, key, modifiers) {
                view.widgets.set_focus(host, None);
            }
            return Some(None);
        }
        let ask = match key {
            "key.keyboard.up" => view.choose_probe(false),
            "key.keyboard.down" => view.choose_probe(true),
            "key.keyboard.right" => view.choose_target(true),
            "key.keyboard.left" => view.choose_target(false),
            "key.keyboard.page.down" => {
                view.page_down();
                return Some(None);
            }
            "key.keyboard.page.up" => {
                view.passed = view.passed.saturating_sub(1);
                return Some(None);
            }
            _ => return None,
        };
        view.help = false;
        Some(ask.map(|what| Asked {
            place: view.place.into(),
            what,
        }))
    });
    let Some(Some(ask)) = taken else {
        return false;
    };
    open().asked.extend(ask);
    true
}

/// A character typed on the screen; true when the name box took it.
pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    with(host, |view| {
        let focused = view.widgets.focused().is_some();
        if focused {
            view.widgets.char_typed(host, c);
        }
        focused
    })
    .unwrap_or(false)
}

/// The module of the card in the open menu's slot.
fn module_shown(host: &dyn ClientHost) -> Option<&'static Module> {
    let stack = host.screen_menu()?.slot(host, SENSOR_MODULE_SLOT)??;
    match sensor::card_of(&stack)?.kind {
        Kind::Sensor(number) => modules::module(number),
        Kind::Transmitter(_) => None,
    }
}

pub fn screen() -> Screen {
    layout(&SLOTS)
}

/// Either block's screen, with the block's slots at `slots`.
pub fn layout(slots: &[[f32; 2]]) -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: slots.iter().copied().map(Some).collect(),
        inventory_x: HOTBAR[0],
        // The hotbar is 58 below the inventory's first row.
        inventory_y: HOTBAR[1] - 58.0,
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    page(host, event, TEXTURE, SLOTS.len());
    let module = module_shown(host);
    with(host, |view| {
        if let Some(module) = module {
            view.insert(module);
        }
        paint(host, event, view, module);
    });
}

fn paint(
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    view: &mut View,
    module: Option<&Module>,
) {
    let [left, top] = event.origin;
    let title = module.map_or("Remote Sensor".to_owned(), |module| {
        format!("Remote Sensor: {}", module.short_name)
    });
    centred(event, &title, 12.0);
    if let Some(target) = view.chosen_target() {
        let name = parse_target(target).map_or(target, |(name, _)| name);
        centred(event, &format!("Target:{name}"), 24.0);
    }

    let probes = view.probes().get(view.top..).unwrap_or_default();
    list(event, probes, view.probe.saturating_sub(view.top));
    if view.help {
        for (row, line) in HELP.iter().enumerate() {
            text(event, RIGHT, row, line, TEXT);
        }
    }
    if let (Some(targets), None) = (&view.targets, view.target) {
        text(event, RIGHT, 1, &format!("Targets:{}", targets.len()), TEXT);
    }
    let rows = view.reading.iter().skip(view.passed);
    for (row, line) in rows.take(MAX_ROWS + 1).enumerate() {
        text(event, RIGHT, row, line, TEXT);
    }

    if let Some(field) = view.widgets.text_field_mut(view.name) {
        field.rect = [
            left + NAME_BOX[0],
            top + NAME_BOX[1],
            NAME_BOX[2],
            NAME_BOX[3],
        ];
    }
    // Only a button's label can be refused, and there is none.
    let _ = view.widgets.draw(event.draw, host, [f32::MIN; 2]);
}

/// The lines and the left list from its first row shown, with the bar on row `chosen`.
pub(crate) fn list(event: &mut ScreenDrawV2Event<'_>, rows: &[&str], chosen: usize) {
    let [left, top] = event.origin;
    let bar = [8.0, 38.0 + ROW * chosen as f32, 92.0, ROW];
    for [x, y, w, h] in [[10.0, 20.0, 237.0, 1.0], [100.0, 43.0, 1.0, 134.0], bar] {
        event.draw.fill([left + x, top + y, w, h], LINE);
    }
    for (row, line) in rows.iter().take(MAX_ROWS + 1).enumerate() {
        let rgb = if row == chosen { CHOSEN } else { TEXT };
        text(event, LIST, row, line, rgb);
    }
}

/// One row of a list whose first is at `at`.
pub(crate) fn text(
    event: &mut ScreenDrawV2Event<'_>,
    [x, y]: [f32; 2],
    row: usize,
    line: &str,
    rgb: u32,
) {
    let at = [event.origin[0] + x, event.origin[1] + y + ROW * row as f32];
    event.draw.text(line, at, 0xFF00_0000 | rgb, false);
}

/// A line round the middle of the screen, with a shadow as all the originals' titles here.
pub(crate) fn centred(event: &mut ScreenDrawV2Event<'_>, text: &str, y: f32) {
    let x = ((SIZE[0] - event.draw.text_width(text)) / 2.0).floor();
    let at = [event.origin[0] + x, event.origin[1] + y];
    event.draw.text(text, at, 0xFF00_0000 | TEXT, true);
}

/// Hides the main inventory and draws the picture of the block with `slots` slots.
pub fn page<'a>(
    host: &dyn ClientHost,
    event: &'a mut ScreenDrawV2Event<'_>,
    texture: &'static str,
    slots: usize,
) -> Page<'a> {
    for slot in slots..slots + MAIN {
        // Each frame, since it lasts one opening only; repeating it does nothing.
        let _ = host.set_screen_slot(slot, None);
    }
    Page::new(event.draw, event.origin, texture, SIZE)
}
