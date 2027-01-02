//! Printed pages and books in hand: a right click opens them to read.

use super::printer::{COLOURS, TEXT, TITLE};
use super::screen::{MOD, letter, window};
use cc::peripherals::{MAX_PAGES, PAGE_HEIGHT};
use cc::terminal::PALETTE;
use mod_api::*;
use rekkit_hooks::bridge;
use std::sync::Mutex;

const ITEMS: [&str; 3] = ["printed_page", "printed_pages", "printed_book"];
const TEXTURE: &str = "computercraft:gui/printout";
const SIZE: [f32; 2] = [172.0, 209.0];
/// How far the pages lie apart.
const STEP: f32 = 8.0;

struct Open {
    text: Vec<String>,
    colours: Vec<String>,
    book: bool,
    page: usize,
    opening: bool,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    for (i, name) in ITEMS.into_iter().enumerate() {
        let item = r.item_key(&format!("computercraft:{name}"));
        r.item_part(item, Printout { book: i == 2 });
    }
}

struct Printout {
    book: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Printout {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(_) = host
            && let Ok(mut open) = OPEN.lock()
        {
            let mut data = bridge::custom_data(event.stack);
            let mut lines = |key: &str| -> Vec<String> {
                let text = data.remove(key).unwrap_or_default();
                text.split('\n')
                    .take(MAX_PAGES * PAGE_HEIGHT as usize)
                    .map(str::to_string)
                    .collect()
            };
            *open = Some(Open {
                text: lines(TEXT),
                colours: lines(COLOURS),
                book: self.book,
                page: 0,
                opening: true,
            });
        }
        Some(InteractionResult::Success)
    }
}

/// A printout's title, for its tooltip.
pub fn title(id: &str, stack: &ItemStack) -> Option<String> {
    let name = id.strip_prefix("computercraft:")?;
    let title = ITEMS
        .contains(&name)
        .then(|| bridge::custom_data(stack).remove(TITLE))?;
    title.filter(|title| !title.is_empty())
}

impl Open {
    fn pages(&self) -> usize {
        self.text.len().div_ceil(PAGE_HEIGHT as usize).max(1)
    }

    fn turn(&mut self, by: isize) {
        let page = self.page.saturating_add_signed(by);
        self.page = page.min(self.pages() - 1);
    }
}

/// Runs `f` on the open printout. None: the screen shows something else.
fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut Open) -> R) -> Option<R> {
    if host.mod_screen() != Some(MOD) {
        return None;
    }
    OPEN.lock().ok()?.as_mut().map(f)
}

pub fn tick(host: &mut dyn ClientHost) {
    let Ok(mut guard) = OPEN.lock() else { return };
    let Some(open) = guard.as_mut() else { return };
    let opening = std::mem::take(&mut open.opening);
    if opening && host.mod_screen() != Some(MOD) {
        host.mod_screen_open(MOD);
    }
    if host.mod_screen() != Some(MOD) {
        *guard = None;
    }
}

/// True when the printout took the key.
pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    with(host, |open| match key {
        "key.keyboard.right" => open.turn(1),
        "key.keyboard.left" => open.turn(-1),
        _ => {}
    })
    .is_some()
}

pub fn scroll(host: &dyn ClientHost, by: f32) -> bool {
    with(host, |open| open.turn(if by < 0.0 { 1 } else { -1 })).is_some()
}

/// `GuiPrintout`: the pages lie on one another, the open one over the ones before it.
pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) -> bool {
    let [width, height] = window(host);
    with(host, |open| {
        let (count, page) = (open.pages(), open.page);
        let spread = (count - 1) as f32 * STEP;
        let x = ((width - SIZE[0] - spread) / 2.0).floor();
        let y = ((height - SIZE[1]) / 2.0).floor();
        let mut part = |from: [f32; 2], size: [f32; 2], to: [f32; 2]| {
            let from = [from[0], from[1], size[0], size[1]];
            draw.sprite(
                TEXTURE,
                from,
                [x + to[0], y + to[1], size[0], size[1]],
                None,
            );
        };
        let tall = SIZE[1];
        if open.book {
            part([220.0, 0.0], [12.0, 233.0], [-8.0, -8.0]);
            part([232.0, 0.0], [12.0, 233.0], [SIZE[0] + spread - 4.0, -8.0]);
            part([0.0, tall], [SIZE[0], 12.0], [0.0, -8.0]);
            part([0.0, 221.0], [SIZE[0], 12.0], [0.0, tall - 4.0]);
            for n in 0..count - 1 {
                let at = SIZE[0] + n as f32 * STEP;
                part([0.0, tall], [STEP, 12.0], [at, -8.0]);
                part([0.0, 221.0], [STEP, 12.0], [at, tall - 4.0]);
            }
        }
        let at = page as f32 * STEP;
        if page > 0 {
            part([0.0, 0.0], [12.0, tall], [0.0, 0.0]);
            for n in 1..page {
                part([12.0, 0.0], [12.0, tall], [n as f32 * STEP, 0.0]);
            }
        }
        part([24.0, 0.0], [86.0, tall], [at, 0.0]);
        if page == 0 {
            part([0.0, 0.0], [12.0, tall], [0.0, 0.0]);
        }
        if page < count - 1 {
            part([208.0, 0.0], [12.0, tall], [spread + 160.0, 0.0]);
            for n in (page..count - 1).rev() {
                part([196.0, 0.0], [12.0, tall], [n as f32 * STEP + 160.0, 0.0]);
            }
            part([110.0, 0.0], [86.0, tall], [at + 86.0, 0.0]);
        } else {
            part([110.0, 0.0], [86.0, tall], [at + 86.0, 0.0]);
            part([208.0, 0.0], [12.0, tall], [at + 160.0, 0.0]);
        }
        let first = page * PAGE_HEIGHT as usize;
        let lines = open.text.iter().zip(open.colours.iter()).skip(first);
        for (row, (text, colours)) in lines.take(PAGE_HEIGHT as usize).enumerate() {
            let mut colours = colours.chars();
            for (column, c) in text.chars().enumerate() {
                let colour = colours.next().and_then(|c| c.to_digit(16)).unwrap_or(0);
                if let Some(byte) = u8::try_from(c).ok().filter(|b| *b > b' ') {
                    let argb = 0xFF00_0000 | PALETTE[colour as usize];
                    let from = [x + at + 13.0, y + 11.0];
                    letter(draw, from, [column as i32, row as i32], byte, argb);
                }
            }
        }
    })
    .is_some()
}
