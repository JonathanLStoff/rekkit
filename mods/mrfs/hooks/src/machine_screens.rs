use crate::network::Kind;
use mod_api::*;
use mrfs::power::CONVERTER_IC_SIZES;
use rekkit_hooks::page::{LABEL, Page};
use std::sync::Mutex;

pub const EX_MODE_BUTTON: i32 = 10;
pub const IC_ON_BUTTON: i32 = 20;
pub const IC_SIZE_BUTTON: i32 = 21;
pub const IC_AMOUNT_BUTTON: i32 = 22;
const EXTRACTOR: &str = "mrfs:extractor";
const CONVERTER: &str = "mrfs:converter";
const EXTRACTOR_GUI: &str = "mrfs:gui/extractor";
const CONVERTER_GUI: &str = "mrfs:gui/converter";
const BUTTONS: [(&str, [f32; 4], i32); 4] = [
    (EXTRACTOR, [8.0, 110.0, 80.0, 16.0], EX_MODE_BUTTON),
    (CONVERTER, [100.0, 30.0, 96.0, 16.0], IC_ON_BUTTON),
    (CONVERTER, [100.0, 50.0, 96.0, 16.0], IC_SIZE_BUTTON),
    (CONVERTER, [100.0, 70.0, 96.0, 16.0], IC_AMOUNT_BUTTON),
];
static PENDING: Mutex<Option<i32>> = Mutex::new(None);

pub fn draw(kind: &Kind, event: &mut ScreenDrawV2Event<'_>) {
    let values: Vec<i64> = event.data.iter().map(|value| i64::from(*value)).collect();
    let at = |index: usize| values.get(index).copied().unwrap_or(0);
    match kind {
        Kind::Extractor => extractor(event, &at),
        Kind::Converter => converter(event, &at),
        Kind::Capacitor | Kind::Projector => {}
    }
}

fn extractor(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let (buffer, capacity, work, cycles, mode, full) =
        (at(0), at(1).max(1), at(2), at(3), at(4), at(5).max(1));
    let mut page = Page::new(event.draw, event.origin, EXTRACTOR_GUI, [176.0, 186.0]);
    page.title("Extractor", 176.0, 6.0);
    page.text(&format!("work: {work} %"), [8.0, 88.0], LABEL);
    page.text(&format!("FE: {buffer} / {capacity}"), [8.0, 100.0], LABEL);
    page.text(&format!("fuel: {cycles} / {full}"), [96.0, 112.0], LABEL);
    let label = if mode == 1 {
        "mode: charge"
    } else {
        "mode: burn"
    };
    page.button(BUTTONS[0].1, label);
    let progress = 79 * work.clamp(0, 100) / 100;
    if progress > 0 {
        page.sprite(
            EXTRACTOR_GUI,
            [176.0, 0.0, progress as f32, 6.0],
            [49.0, 89.0],
            None,
        );
    }
    let fuel = 32 * cycles.clamp(0, full) / full;
    if fuel > 0 {
        page.sprite(
            EXTRACTOR_GUI,
            [179.0, 81.0, fuel as f32, 32.0],
            [73.0, 50.0],
            None,
        );
    }
    let fill = 24 * buffer.clamp(0, capacity) / capacity;
    if fill > 0 {
        let top = (24 - fill) as f32;
        page.sprite(
            EXTRACTOR_GUI,
            [219.0, 80.0 + top, 32.0, fill as f32],
            [137.0, 60.0 + top],
            None,
        );
    }
}

fn converter(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let (on, size, amount, stored, capacity) = (at(0), at(1), at(2), at(3), at(4).max(1));
    let mut page = Page::new(event.draw, event.origin, CONVERTER_GUI, [256.0, 216.0]);
    page.title("Force Energy Converter", 256.0, 6.0);
    page.text(&format!("FE: {stored} / {capacity}"), [14.0, 50.0], LABEL);
    let index = usize::try_from(size)
        .unwrap_or(0)
        .min(CONVERTER_IC_SIZES.len() - 1);
    let packet = CONVERTER_IC_SIZES[index];
    let output = if on == 1 { "output: on" } else { "output: off" };
    page.button(BUTTONS[1].1, output);
    page.button(BUTTONS[2].1, &format!("packet: {packet} EU"));
    page.button(BUTTONS[3].1, &format!("packets: {amount}"));
    let fill = 76 * stored.clamp(0, capacity) / capacity;
    if fill > 0 {
        page.sprite(
            CONVERTER_GUI,
            [0.0, 233.0, fill as f32, 23.0],
            [14.0, 65.0],
            None,
        );
    }
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let Some(menu) = host.screen_menu() else {
        return false;
    };
    let Some(Some(kind)) = menu.kind(host) else {
        return false;
    };
    let inside = |rect: &[f32; 4]| {
        (rect[0]..rect[0] + rect[2]).contains(&at[0])
            && (rect[1]..rect[1] + rect[3]).contains(&at[1])
    };
    let Some(id) = BUTTONS
        .iter()
        .find(|(name, rect, _)| *name == kind && inside(rect))
        .map(|(_, _, id)| *id)
    else {
        return false;
    };
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
    if let Ok(mut pending) = PENDING.lock() {
        *pending = Some(id);
    }
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(id) = PENDING.lock().ok().and_then(|mut pending| pending.take()) else {
        return;
    };
    if let Some(menu) = host.screen_menu() {
        menu.click_button(host, id);
    }
}
