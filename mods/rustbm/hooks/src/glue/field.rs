use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};

pub struct Field {
    pub rect: [f32; 4],
    pub digits: usize,
    pub minus: bool,
    pub range: [i32; 2],
}

struct Focus {
    field: Option<usize>,
    at: Option<[i32; 3]>,
    keys: Vec<i32>,
}

static FOCUS: Mutex<Focus> = Mutex::new(Focus {
    field: None,
    at: None,
    keys: Vec::new(),
});

pub const LINE: usize = 100;
pub const LINE_MAX: usize = 30;
static LINE_TEXT: Mutex<String> = Mutex::new(String::new());

static LINE_SHOWN: AtomicBool = AtomicBool::new(false);

pub fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    let [x, y, w, h] = rect;
    let [px, py] = at;
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

pub fn click(host: &dyn ClientHost, fields: &[Field], at: [f32; 2]) -> bool {
    let Ok(mut focus) = FOCUS.lock() else {
        return false;
    };
    let hit = fields.iter().position(|field| inside(field.rect, at));
    focus.field = hit;
    focus.at = host.screen_pos();
    hit.is_some()
}

pub fn click_line(host: &dyn ClientHost, rect: [f32; 4], at: [f32; 2]) -> bool {
    let Ok(mut focus) = FOCUS.lock() else {
        return false;
    };
    let hit = inside(rect, at);
    focus.field = hit.then_some(LINE);
    focus.at = host.screen_pos();
    hit
}

pub fn focused(host: &dyn ClientHost, index: usize) -> bool {
    FOCUS
        .lock()
        .is_ok_and(|focus| focus.field == Some(index) && focus.at == host.screen_pos())
}

fn push(host: &dyn ClientHost, c: char) -> bool {
    let Ok(mut focus) = FOCUS.lock() else {
        return false;
    };
    let Some(index) = focus.field else {
        return false;
    };

    if focus.at != host.screen_pos() {
        return false;
    }
    if index == LINE && !line_edit(c) {
        return true;
    }
    focus.keys.push(key_id(index, c));
    true
}

fn line_edit(c: char) -> bool {
    let Ok(mut text) = LINE_TEXT.lock() else {
        return false;
    };
    match c {
        '\u{8}' => {
            text.pop();
        }
        '\r' => text.clear(),
        _ if text.chars().count() < LINE_MAX => text.push(c),
        _ => return false,
    }
    true
}

pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    match key {
        "key.keyboard.backspace" => push(host, '\u{8}'),
        "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
            focused(host, LINE) && push(host, '\r')
        }
        "key.keyboard.escape" => false,

        _ => focused(host, LINE),
    }
}

pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    !c.is_control() && push(host, c)
}

pub fn send(host: &mut dyn ClientHost) {
    let keys = match FOCUS.lock() {
        Ok(mut focus) if !focus.keys.is_empty() => std::mem::take(&mut focus.keys),
        _ => return,
    };
    if let Some(menu) = host.screen_menu() {
        for id in keys {
            menu.click_button(host, id);
        }
    }
}

fn key_id(index: usize, c: char) -> i32 {
    ((index as i32 + 1) << 16) | c as i32
}

pub fn split(id: i32) -> Option<(usize, char)> {
    let index = id >> 16;
    if index < 1 {
        return None;
    }
    let c = char::from_u32((id & 0xFFFF) as u32)?;
    Some(((index - 1) as usize, c))
}

pub fn edit(value: i32, field: &Field, c: char) -> i32 {
    match (c, c.to_digit(10)) {
        ('\u{8}', _) => value / 10,
        ('-', _) if field.minus => -value,
        (_, Some(d)) if value.unsigned_abs().to_string().len() < field.digits => {
            let d = d as i32;
            if value < 0 {
                value * 10 - d
            } else {
                value * 10 + d
            }
        }
        _ => value,
    }
}

pub fn clamp(field: &Field, value: i32) -> i32 {
    value.clamp(field.range[0], field.range[1])
}

fn cursor(on_focus: bool) -> &'static str {
    let on = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .is_ok_and(|now| now.as_millis() / 100 % 8 >= 4);
    if on_focus && on { "|" } else { "" }
}

pub fn draw(page: &mut Page, host: &dyn ClientHost, index: usize, field: &Field, value: i32) {
    let on_focus = focused(host, index);
    let shown = if on_focus { value } else { clamp(field, value) };
    let at = [field.rect[0] + 2.0, field.rect[1] + 2.0];
    page.text(&format!("{shown}{}", cursor(on_focus)), at, LABEL);
}

pub fn focus_first(host: &dyn ClientHost) {
    if LINE_SHOWN.swap(true, Ordering::Relaxed) {
        return;
    }
    if let Ok(mut focus) = FOCUS.lock() {
        focus.field = Some(LINE);
        focus.at = host.screen_pos();
    }
}

pub fn unfocus_line() {
    LINE_SHOWN.store(false, Ordering::Relaxed);
}

pub fn draw_line(page: &mut Page, host: &dyn ClientHost, rect: [f32; 4]) {
    let text = LINE_TEXT
        .lock()
        .map(|text| text.to_string())
        .unwrap_or_default();
    let at = [rect[0] + 2.0, rect[1] + 2.0];
    page.text(&format!("{text}{}", cursor(focused(host, LINE))), at, LABEL);
}
