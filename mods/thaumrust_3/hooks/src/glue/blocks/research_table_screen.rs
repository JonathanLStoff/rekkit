//! What is drawn over the research table's panel, and its tooltips. The panel, the slots and the clicks are
//! `research_table`'s; the rules are in `tc::research_table_screen`.

use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use mod_api::client::hud_layout::PoseOp;
use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::research::book::lang_key;
use tc::research::list::ResearchList;
use tc::research::notes::Note;
use tc::research_table::{Button, NOTES_SLOT, Shown};
use tc::research_table_screen::{self as rules, Parchment, Stroke};

use super::research_table::{Look, button_usable, look_with, paused};
use crate::glue::client::aspect_icon::AspectIcon;
use crate::glue::items::research_items;
use crate::glue::research;

const PICTURE: &str = "thaumrust_3:gui/guiresearchtable";
const PARCHMENT: &str = "thaumrust_3:gui/parchment";
/// The enchanting table's letters.
const SECRET: &str = "minecraft:alt";

/// The original moves the parchment once a frame.
const FRAMES_A_SECOND: f64 = 60.0;
/// Not drawn for this many of them: the screen was closed, and opens with the parchment rolled up.
const CLOSED_AFTER: u64 = 30;
const TICKS_A_SECOND: f64 = 20.0;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);
/// The open table's parchment, and the frame it was last moved in.
static UNROLLED: Mutex<(Parchment, u64)> = Mutex::new((Parchment::rolled(), 0));

fn unrolled() -> MutexGuard<'static, (Parchment, u64)> {
    UNROLLED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_: &mut dyn Registrar) {
    look_with(Look { draw, tooltip });
}

/// The notes in the open table.
fn notes(host: &dyn ClientHost, list: &ResearchList) -> Option<Note> {
    let stack = host.screen_menu()?.slot(host, NOTES_SLOT).flatten()?;
    research_items::read(list, &stack)
}

fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let [x, y] = event.origin;
    let shown = Shown::from_data(event.data);
    let usable = button_usable(host, event.data) && !paused();
    let looks = [
        (Button::Research, rules::research_from(usable)),
        (Button::Switch, rules::switch_from(shown.thorough)),
    ];
    for (button, [from_x, from_y]) in looks {
        let [left, top, width, height] = button.area();
        let from = [from_x, from_y, width, height];
        let to = [x + left, y + top, width, height];
        event.draw.sprite(PICTURE, from, to, None);
    }

    let list = research::list(host);
    let notes = notes(host, &list);
    for (index, offer) in shown.offered.iter().enumerate() {
        let Some(offer) = offer else { continue };
        let failed = notes.as_ref().map_or(0, |note| note.failed(offer.aspect));
        let icon = AspectIcon {
            amount: offer.amount,
            bonus: rules::shown_bonus(offer.bonus),
            opacity: rules::opacity(failed),
            ..AspectIcon::new(offer.aspect)
        };
        let [left, top] = rules::offer_place(index);
        icon.draw(event.draw, [x + left, y + top]);
    }

    let aspects = notes
        .as_ref()
        .map_or_else(Vec::new, |note| rules::note_aspects(&list, note));
    if let Some(note) = &notes {
        for shown in &aspects {
            let [left, top] = shown.at.map(|at| at as f32);
            AspectIcon::new(shown.aspect).draw(event.draw, [x + left, y + top]);
        }
        let now = START.elapsed();
        let tick = (now.as_secs_f64() * TICKS_A_SECOND) as u32;
        let mut random = XorShift64::new(now.as_nanos() as u64);
        let width = 1.0 / host.gui_scale().unwrap_or(1).max(1) as f32;
        for stroke in rules::strokes(&aspects, note.total_progress(&list), &mut random) {
            if let Some(corners) = corners(&stroke, [x, y], width) {
                event.draw.quad(corners, stroke.color(tick));
            }
        }
    }

    let [mouse_x, mouse_y] = host.cursor();
    let mouse = [mouse_x - x, mouse_y - y];
    if let Some(word) = rules::label(mouse, shown.thorough) {
        let left = rules::label_left(event.draw.text_width(word));
        let at = [x + left, y + rules::LABEL[1]];
        event
            .draw
            .text_scaled(word, at, rules::LABEL_COLOR, false, rules::LABEL_SCALE);
    }
    // Nothing shows of notes that were not worked on, not even the parchment.
    if let Some(note) = notes.filter(|_| !aspects.is_empty()) {
        let scale = unroll(mouse);
        parchment(host, event.draw, &list, &note, [x, y], scale);
    }
}

/// The corners of a line this wide; none for one without length.
fn corners(stroke: &Stroke, [x, y]: [f32; 2], width: f32) -> Option<[[f32; 2]; 4]> {
    let place = |[left, top]: [i32; 2]| [x + left as f32, y + top as f32];
    let ([ax, ay], [bx, by]) = (place(stroke.from), place(stroke.to));
    let length = (bx - ax).hypot(by - ay);
    if length == 0.0 {
        return None;
    }
    let [dx, dy] = [ay - by, bx - ax].map(|part| part / length * width / 2.0);
    Some([
        [ax + dx, ay + dy],
        [ax - dx, ay - dy],
        [bx - dx, by - dy],
        [bx + dx, by + dy],
    ])
}

/// Moves the parchment on to now and gives its scale.
fn unroll(mouse: [f32; 2]) -> f32 {
    let now = (START.elapsed().as_secs_f64() * FRAMES_A_SECOND) as u64;
    let (parchment, last) = &mut *unrolled();
    let frames = now.saturating_sub(*last);
    *last = now;
    if frames > CLOSED_AFTER {
        *parchment = Parchment::rolled();
    } else {
        for _ in 0..frames {
            parchment.step(mouse);
        }
    }
    parchment.scale()
}

/// The parchment with the research's text.
fn parchment(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    list: &ResearchList,
    note: &Note,
    [x, y]: [f32; 2],
    scale: f32,
) {
    let size = rules::PARCHMENT_SIZE;
    let [left, top] = [x + rules::PARCHMENT_AT[0], y + rules::PARCHMENT_AT[1]];
    let to = [left, top, size * scale, size * scale];
    draw.sprite(PARCHMENT, [0.0, 0.0, size, size], to, None);

    let Some(entry) = list.get(note.key()) else {
        return;
    };
    let text = host.translate(&lang_key(entry.key, "long"));
    let mut style = TextStyle::default();
    if rules::parchment_is_secret(note.total_progress(list)) {
        style.font = Some(SECRET.to_owned());
    }
    let text = Text::literal(text.unwrap_or_else(|| entry.long_text().to_owned()));
    let text = text.with_style(style);
    let first = rules::parchment_text_top(host.text_width(&text).unwrap_or(0));
    let lines = host.text_split(&text, rules::PARCHMENT_TEXT_WRAP);

    let scale = scale * rules::PARCHMENT_TEXT_SCALE;
    let mut paint = vec![GuiDraw::Push(vec![
        PoseOp::Translate(left, top),
        PoseOp::Scale(scale, scale),
    ])];
    paint.extend(
        (0..)
            .zip(lines.unwrap_or_default())
            .map(|(row, text)| GuiDraw::Text {
                text,
                x: rules::PARCHMENT_TEXT_LEFT,
                y: first + row * rules::PARCHMENT_LINE,
                color: rules::PARCHMENT_INK,
                shadow: false,
            }),
    );
    paint.push(GuiDraw::Pop);
    if let Err(error) = draw.gui_paint(&paint) {
        log::error!("the text of {} was not drawn: {error:?}", entry.key);
    }
}

fn tooltip(host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
    let offered = Shown::from_data(event.data).offered;
    if let Some(offer) = rules::offer_at(&offered, event.at) {
        event.lines.extend(rules::aspect_lines(offer.aspect));
        return;
    }
    let list = research::list(host);
    let Some(note) = notes(host, &list) else {
        return;
    };
    let aspects = rules::note_aspects(&list, &note);
    // The parchment lies over the aspects and, in the original, over their tooltips.
    if !aspects.is_empty() && unrolled().0.covers(event.at) {
        return;
    }
    if let Some(aspect) = rules::note_aspect_at(&aspects, event.at) {
        event.lines.extend(aspect.tooltip());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_is_as_wide_as_asked() {
        let stroke = |to| Stroke {
            from: [1, 2],
            to,
            opacity: 1.0,
        };
        let flat = corners(&stroke([5, 2]), [100.0, 50.0], 0.5);
        assert_eq!(
            flat,
            Some([
                [101.0, 52.25],
                [101.0, 51.75],
                [105.0, 51.75],
                [105.0, 52.25]
            ])
        );
        assert_eq!(corners(&stroke([1, 2]), [0.0; 2], 1.0), None);
    }
}
