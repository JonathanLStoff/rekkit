//! A computer's screen on the client (`GuiComputer`, `GuiTerminal`): it draws what the server shows and sends
//! back keys and clicks.

use super::net::{self, Input, Shown};
use cc::keys;
use cc::terminal::{PALETTE, Terminal};
use mod_api::*;
use std::sync::Mutex;

pub const MOD: &str = "computercraft";
/// Around the characters, and the frame around that.
const MARGIN: f32 = 2.0;
const FRAME: f32 = 12.0;
const CELL: [f32; 2] = [6.0, 9.0];
/// Ticks Ctrl+T, R or S must be held.
const HOLD: u32 = 20;
/// The longest paste.
const PASTE: usize = 128;

/// What a viewer does with a computer; the numbers go over the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Did {
    Key,
    Type,
    Click,
    Drag,
    Scroll,
    Terminate,
    Reboot,
    Shutdown,
    Close,
}

const DEEDS: [Did; 9] = [
    Did::Key,
    Did::Type,
    Did::Click,
    Did::Drag,
    Did::Scroll,
    Did::Terminate,
    Did::Reboot,
    Did::Shutdown,
    Did::Close,
];

impl Did {
    pub fn from_number(n: u8) -> Option<Self> {
        DEEDS.get(n as usize).copied()
    }
}

struct View {
    pos: [i32; 3],
    /// It is a part of the turtle's menu.
    turtle: bool,
    on: bool,
    coloured: bool,
    term: Terminal,
    /// It has yet to be opened.
    opening: bool,
    /// Ticks T, R and S were held with Ctrl.
    held: [u32; 3],
    ticks: u32,
    /// The button held, and the cell it was last over.
    pressed: Option<(i32, [i32; 2])>,
    waiting: Vec<Input>,
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);

impl View {
    fn send(&mut self, did: Did, [a, b, c]: [i32; 3], text: &str) {
        let [x, y, z] = self.pos;
        self.waiting.push(Input {
            x,
            y,
            z,
            what: did as u8,
            a,
            b,
            c,
            text: text.into(),
        });
    }

    fn size(&self) -> [f32; 2] {
        [
            self.term.width as f32 * CELL[0] + 2.0 * MARGIN,
            self.term.height as f32 * CELL[1] + 2.0 * MARGIN,
        ]
    }

    /// Top left of the characters' margin on a screen of this size.
    fn origin(&self, [_, _, w, h]: [f32; 4]) -> [f32; 2] {
        let size = self.size();
        [((w - size[0]) / 2.0).floor(), ((h - size[1]) / 2.0).floor()]
    }
}

/// The server's picture of a computer.
pub fn shown(shown: Shown) {
    let mut term = Terminal::new(shown.width.clamp(1, 256), shown.height.clamp(1, 256));
    if !term.unpack(&shown.cells) {
        return;
    }
    (term.x, term.y) = (shown.cursor_x, shown.cursor_y);
    term.blink = shown.cursor_x >= 0;
    term.text = shown.cursor_colour & 15;
    let Ok(mut view) = VIEW.lock() else { return };
    let pos = [shown.x, shown.y, shown.z];
    match view.as_mut() {
        Some(view) if view.pos == pos => {
            (view.on, view.term) = (shown.on, term);
            view.opening |= shown.open;
        }
        _ if shown.open => {
            *view = Some(View {
                pos,
                turtle: shown.turtle,
                on: shown.on,
                coloured: shown.coloured,
                term,
                opening: true,
                held: [0; 3],
                ticks: 0,
                pressed: None,
                waiting: Vec::new(),
            });
        }
        _ => {}
    }
}

fn is_open(host: &dyn ClientHost, view: &View) -> bool {
    match view.turtle {
        true => host.screen_pos() == Some(view.pos),
        false => host.mod_screen() == Some(MOD),
    }
}

/// Runs `f` on the open computer's or turtle's view.
fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut View) -> R) -> Option<R> {
    let mut view = VIEW.lock().ok()?;
    view.as_mut().filter(|view| is_open(host, view)).map(f)
}

/// The same, on a computer's alone: a turtle leaves the mouse to its slots.
fn alone<R>(host: &dyn ClientHost, f: impl FnOnce(&mut View) -> R) -> Option<R> {
    with(host, |view| (!view.turtle).then(|| f(view))).flatten()
}

/// The screen in the turtle's menu, its margin at `at`.
pub fn inside(host: &dyn ClientHost, draw: &mut dyn DrawContext, at: [f32; 2]) {
    with(host, |view| {
        let [w, h] = view.size();
        draw.fill([at[0], at[1], w, h], 0xFF00_0000 | PALETTE[0]);
        let cursor = view.on && view.ticks / 6 % 2 == 0;
        characters(draw, at.map(|n| n + MARGIN), &view.term, cursor);
    });
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(senders) = net::SENDERS.get() else {
        return;
    };
    let Ok(mut guard) = VIEW.lock() else { return };
    let Some(view) = guard.as_mut() else { return };
    if view.opening && view.turtle {
        // Its menu comes in a message of its own.
        view.ticks += 1;
        view.opening = !is_open(host, view) && view.ticks < 40;
        if view.opening {
            return;
        }
    }
    if view.opening {
        view.opening = false;
        if host.mod_screen() != Some(MOD) && !host.mod_screen_open(MOD) {
            view.send(Did::Close, [0; 3], "");
        }
    }
    let open = is_open(host, view);
    if open {
        view.ticks += 1;
        let down = |key: &str| host.is_key_down(&format!("key.keyboard.{key}"));
        let ctrl = down("left.control") || down("right.control");
        let combos = [
            ("t", Did::Terminate),
            ("r", Did::Reboot),
            ("s", Did::Shutdown),
        ];
        for (i, (key, did)) in combos.into_iter().enumerate() {
            view.held[i] = if ctrl && down(key) {
                view.held[i] + 1
            } else {
                0
            };
            if view.held[i] == HOLD {
                view.send(did, [0; 3], "");
            }
        }
    } else {
        view.send(Did::Close, [0; 3], "");
    }
    for input in std::mem::take(&mut view.waiting) {
        let _ = senders.input.send(host, &input);
    }
    if !open {
        *guard = None;
    }
}

pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    if key == "key.keyboard.escape" {
        return false;
    }
    with(host, |view| {
        let down = |key: &str| host.is_key_down(&format!("key.keyboard.{key}"));
        let ctrl = down("left.control") || down("right.control");
        if ctrl && key == "key.keyboard.v" {
            let text = host.clipboard_text().unwrap_or_default();
            let line: String = text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(PASTE)
                .collect();
            view.send(Did::Type, [0; 3], &line);
        } else if view.held.iter().all(|ticks| *ticks < HOLD / 2)
            && let Some(code) = keys::code(key)
        {
            view.send(Did::Key, [code, 0, 0], "");
        }
    })
    .is_some()
}

pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    with(host, |view| {
        if view.held.iter().all(|ticks| *ticks < HOLD / 2) {
            view.send(Did::Type, [0; 3], &c.to_string());
        }
    })
    .is_some()
}

/// The window's size in the screen's pixels.
pub fn window(host: &dyn ClientHost) -> [f32; 2] {
    let scale = host.gui_scale().unwrap_or(1).max(1) as f32;
    host.window_size()
        .unwrap_or([0; 2])
        .map(|n| (n as f32 / scale).ceil())
}

/// The cell under the pointer.
fn cell(host: &dyn ClientHost, view: &View, mouse: [f32; 2]) -> Option<[i32; 2]> {
    let [w, h] = window(host);
    let origin = view.origin([0.0, 0.0, w, h]);
    let size = view.size();
    let at = [mouse[0] - origin[0], mouse[1] - origin[1]];
    if !(0..2).all(|i| at[i] >= 0.0 && at[i] < size[i]) {
        return None;
    }
    let last = [view.term.width - 1, view.term.height - 1];
    Some(std::array::from_fn(|i| {
        (((at[i] - MARGIN) / CELL[i]).floor() as i32).clamp(0, last[i])
    }))
}

pub fn press(host: &dyn ClientHost, button: i32, mouse: [f32; 2]) -> bool {
    alone(host, |view| {
        if let Some(at) = cell(host, view, mouse).filter(|_| view.coloured && button < 3) {
            view.pressed = Some((button, at));
            view.send(Did::Click, [button + 1, at[0], at[1]], "");
        }
    })
    .is_some()
}

pub fn release(host: &dyn ClientHost) -> bool {
    alone(host, |view| view.pressed = None).is_some()
}

pub fn drag(host: &dyn ClientHost, mouse: [f32; 2]) -> bool {
    alone(host, |view| {
        if let (Some((button, last)), Some(at)) = (view.pressed, cell(host, view, mouse))
            && at != last
        {
            view.pressed = Some((button, at));
            view.send(Did::Drag, [button + 1, at[0], at[1]], "");
        }
    })
    .is_some()
}

pub fn scroll(host: &dyn ClientHost, mouse: [f32; 2], by: f32) -> bool {
    alone(host, |view| {
        if let Some(at) = cell(host, view, mouse).filter(|_| view.coloured && by != 0.0) {
            let way = if by > 0.0 { -1 } else { 1 };
            view.send(Did::Scroll, [way, at[0], at[1]], "");
        }
    })
    .is_some()
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let [w, h] = window(host);
    alone(host, |view| {
        let origin = view.origin([0.0, 0.0, w, h]);
        frame(event.draw, origin, view.size(), view.coloured);
        let at = [origin[0] + MARGIN, origin[1] + MARGIN];
        let cursor = view.on && view.ticks / 6 % 2 == 0;
        characters(event.draw, at, &view.term, cursor);
    });
}

/// The case around a screen of `size` at `at`.
fn frame(draw: &mut dyn DrawContext, at: [f32; 2], size: [f32; 2], coloured: bool) {
    let texture = match coloured {
        true => "computercraft:gui/corners_advanced",
        false => "computercraft:gui/corners",
    };
    let [w, h] = size;
    let mut part = |from: [f32; 4], to: [f32; 4]| {
        draw.sprite(
            texture,
            from,
            [at[0] + to[0], at[1] + to[1], to[2], to[3]],
            None,
        );
    };
    let (f, foot) = (FRAME, 16.0);
    part([12.0, 28.0, f, f], [-f, -f, f, f]);
    part([12.0, 40.0, f, foot], [-f, h, f, foot]);
    part([24.0, 28.0, f, f], [w, -f, f, f]);
    part([24.0, 40.0, f, foot], [w, h, f, foot]);
    // The edges are strips of one colour each: stretched, they fit any size.
    part([0.0, 0.0, 256.0, f], [0.0, -f, w, f]);
    part([0.0, 12.0, 256.0, foot], [0.0, h, w, foot]);
    part([0.0, 28.0, f, 220.0], [-f, 0.0, f, h]);
    part([36.0, 28.0, f, 220.0], [w, 0.0, f, h]);
    draw.fill([at[0], at[1], w, h], 0xFF00_0000 | PALETTE[0]);
}

/// The characters of a screen, its first at `at`. The border has the colours of the characters next to it.
pub fn characters(draw: &mut dyn DrawContext, at: [f32; 2], term: &Terminal, cursor: bool) {
    let rgb = |colour: u8| 0xFF00_0000 | PALETTE[(colour & 15) as usize];
    for y in 0..term.height {
        let row = term.row(y);
        let top = if y == 0 { MARGIN } else { 0.0 };
        let foot = if y == term.height - 1 { MARGIN } else { 0.0 };
        let mut from = 0;
        while from < row.len() {
            let back = row[from].back;
            let run = row[from..].iter().take_while(|c| c.back == back).count();
            let left = if from == 0 { MARGIN } else { 0.0 };
            let right = if from + run == row.len() { MARGIN } else { 0.0 };
            if back != 0 {
                let to = [
                    at[0] + from as f32 * CELL[0] - left,
                    at[1] + y as f32 * CELL[1] - top,
                    run as f32 * CELL[0] + left + right,
                    CELL[1] + top + foot,
                ];
                draw.fill(to, rgb(back));
            }
            from += run;
        }
        for (x, cell) in row.iter().enumerate().filter(|(_, c)| c.byte > b' ') {
            letter(draw, at, [x as i32, y], cell.byte, rgb(cell.text));
        }
    }
    if cursor && term.blinking() {
        letter(draw, at, [term.x, term.y], b'_', rgb(term.text));
    }
}

/// One character in the middle of its cell.
pub fn letter(draw: &mut dyn DrawContext, at: [f32; 2], [x, y]: [i32; 2], byte: u8, argb: u32) {
    let text = char::from(byte).to_string();
    let inset = ((CELL[0] - draw.text_width(&text)) / 2.0).ceil().max(0.0);
    let to = [
        at[0] + x as f32 * CELL[0] + inset,
        at[1] + y as f32 * CELL[1],
    ];
    draw.text(&text, to, argb, false);
}
