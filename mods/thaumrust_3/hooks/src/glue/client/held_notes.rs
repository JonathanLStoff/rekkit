//! Research notes and the Discovery held up in both hands: a parchment with the title, the aspects and the text
//! (`HandheldItemRenderer#renderResearchNotes`). What shows at which progress is in `tc::client::notes_view`.

use std::sync::OnceLock;

use mod_api::text::TextStyle;
use mod_api::{BlockEntityDrawContext, ClientHost, ItemKey, Registrar, RenderHandEvent, Text};
use tc::aspects::aspect::Aspect;
use tc::client::notes_view::{
    ICON_HALF, INK, Icon, LINE_HEIGHT, MARGIN, NotesView, PERCENT_AT, PERCENT_SCALE, SHEET,
    TEXT_SCALE, TEXT_WRAP, TITLE_AT, title_scale,
};
use tc::items::research_items::{DISCOVERY, NOTES};
use tc::research::book::lang_key;
use tc::research::entry::Entry;
use tc::research::list::ResearchList;
use tc::research::notes::Note;

use super::held_items::in_both_hands;
use crate::glue::items::research_items::read;
use crate::glue::research;

const PARCHMENT: &str = "thaumrust_3:gui/parchment";
/// The enchanting table's letters.
const SECRET: &str = "minecraft:alt";
/// The sheet's units in the square of `in_both_hands`.
const UNIT: f32 = 2.0 / SHEET;
/// How far text and icons lie before the parchment, and the title before those, in units.
const LIFT: f32 = -0.02;
const TITLE_LIFT: f32 = -0.04;
const WHITE: u32 = 0xFF_FFFF;

static ITEMS: OnceLock<[ItemKey; 2]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    ITEMS.get_or_init(|| [NOTES, DISCOVERY].map(|id| r.item_key(id)));
}

/// True when it drew notes: the item's own model is then to be left out.
pub fn render_hand(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> bool {
    let Some(stack) = event.render.stack else {
        return false;
    };
    let item = stack.item();
    if !ITEMS.get().is_some_and(|items| items.contains(&item)) {
        return false;
    }
    let list = research::list(host);
    let note = read(&list, stack);
    in_both_hands(host, event, item, |draw, _| {
        draw.scale([UNIT; 3]);
        square(
            draw,
            PARCHMENT,
            [SHEET / 2.0; 2],
            SHEET / 2.0 + MARGIN,
            WHITE,
        );
        // Blank notes are an empty sheet.
        if let Some(note) = &note {
            written(host, draw, &list, note);
        }
    })
}

fn written(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    list: &ResearchList,
    note: &Note,
) {
    let view = NotesView::new(list, note);
    let entry = list.get(note.key());
    if let Some(entry) = entry {
        let title = letters(name(host, entry), view.secret_title);
        let scale = title_scale(draw.text_width(&title).unwrap_or(0.0));
        write(draw, [&title], TITLE_AT, TITLE_LIFT, scale);
    }
    for icon in &view.icons {
        aspect(draw, icon);
    }
    if let Some(entry) = entry {
        let text = letters(long_text(host, entry), view.secret_text);
        let lines = host.text_split(&text, TEXT_WRAP).unwrap_or_default();
        write(draw, &lines, view.text_at, LIFT, TEXT_SCALE);
    }
}

fn name(host: &dyn ClientHost, entry: &Entry) -> String {
    let name = host.translate(&lang_key(entry.key, "name"));
    name.unwrap_or_else(|| entry.name().to_owned())
}

fn long_text(host: &dyn ClientHost, entry: &Entry) -> String {
    let text = host.translate(&lang_key(entry.key, "long"));
    text.unwrap_or_else(|| entry.long_text().to_owned())
}

fn letters(text: String, secret: bool) -> Text {
    let mut style = TextStyle::default();
    if secret {
        style.font = Some(SECRET.to_owned());
    }
    Text::literal(text).with_style(style)
}

/// Writes lines one below the other, the first with its top left at `at`.
fn write<'a>(
    draw: &mut dyn BlockEntityDrawContext,
    lines: impl IntoIterator<Item = &'a Text>,
    [x, y]: [f32; 2],
    lift: f32,
    scale: f32,
) {
    draw.push();
    draw.translate([x, y, lift]);
    draw.scale([scale, scale, 1.0]);
    let mut top = 0.0;
    for line in lines {
        // Only text nested too deep is refused; ours is flat.
        let _ = draw.text(line, [0.0, top], INK, false, None);
        top += LINE_HEIGHT;
    }
    draw.pop();
}

fn aspect(draw: &mut dyn BlockEntityDrawContext, icon: &Icon) {
    let (shown, tint) = match icon.aspect {
        Some(aspect) => (aspect, aspect.color()),
        None => (Aspect::Unknown, WHITE),
    };
    draw.push();
    draw.translate([0.0, 0.0, LIFT]);
    let sprite = format!("thaumrust_3:gui/aspects/{}", shown.key());
    square(draw, &sprite, icon.at, ICON_HALF, tint);
    draw.pop();
    if let Some(percent) = icon.percent {
        let at = [icon.at[0] + PERCENT_AT[0], icon.at[1] + PERCENT_AT[1]];
        let text = Text::literal(format!("{percent}%"));
        write(draw, [&text], at, LIFT, PERCENT_SCALE);
    }
}

/// A whole sprite, upright on the sheet, facing the player.
fn square(
    draw: &mut dyn BlockEntityDrawContext,
    sprite: &str,
    [x, y]: [f32; 2],
    half: f32,
    tint: u32,
) {
    let (left, right, top, bottom) = (x - half, x + half, y - half, y + half);
    let corners = [
        [left, top, 0.0],
        [left, bottom, 0.0],
        [right, bottom, 0.0],
        [right, top, 0.0],
    ];
    draw.quad(sprite, corners, [0.0, 0.0, 16.0, 16.0], tint);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes down the quads and texts, with the place the pose gives them.
    #[derive(Default)]
    struct Paper {
        quads: Vec<(String, [[f32; 3]; 4], u32)>,
        texts: Vec<([f32; 2], f32)>,
        /// Shift and scale.
        pose: Vec<([f32; 3], f32)>,
    }

    impl Paper {
        fn now(&self) -> ([f32; 3], f32) {
            self.pose.last().copied().unwrap_or(([0.0; 3], 1.0))
        }
    }

    impl BlockEntityDrawContext for Paper {
        fn push(&mut self) {
            self.pose.push(self.now());
        }
        fn pop(&mut self) {
            self.pose.pop();
        }
        fn translate(&mut self, by: [f32; 3]) {
            self.pose.last_mut().unwrap().0 = by;
        }
        fn scale(&mut self, by: [f32; 3]) {
            self.pose.last_mut().unwrap().1 = by[0];
        }
        fn quad(&mut self, sprite: &str, at: [[f32; 3]; 4], _: [f32; 4], tint: u32) -> bool {
            self.quads.push((sprite.into(), at, tint));
            true
        }
        fn text(
            &mut self,
            _: &Text,
            at: [f32; 2],
            color: u32,
            _: bool,
            _: Option<u32>,
        ) -> Result<f32, mod_api::text::TextFormError> {
            assert_eq!(color, INK);
            let ([x, y, _], scale) = self.now();
            self.texts
                .push(([x + at[0] * scale, y + at[1] * scale], scale));
            Ok(0.0)
        }
    }

    fn drawn(icon: Icon) -> Paper {
        let mut paper = Paper::default();
        aspect(&mut paper, &icon);
        assert!(paper.pose.is_empty());
        paper
    }

    #[test]
    fn a_known_aspect_has_its_icon_colour_and_percentage() {
        let paper = drawn(Icon {
            at: [15.0, 28.0],
            aspect: Some(Aspect::Fire),
            percent: Some(34),
        });
        let (sprite, corners, tint) = &paper.quads[0];
        assert_eq!(sprite, "thaumrust_3:gui/aspects/fire");
        assert_eq!(*tint, Aspect::Fire.color());
        assert_eq!(
            (corners[0], corners[2]),
            ([9.0, 22.0, 0.0], [21.0, 34.0, 0.0])
        );
        let ([x, y], scale) = paper.texts[0];
        assert!((x - 22.28).abs() < 1e-4 && (y - 26.32).abs() < 1e-4);
        assert_eq!(scale, PERCENT_SCALE);
    }

    #[test]
    fn an_unknown_aspect_is_untinted_and_without_percentage() {
        let paper = drawn(Icon {
            at: [15.0, 28.0],
            aspect: None,
            percent: None,
        });
        assert_eq!(paper.quads[0].0, "thaumrust_3:gui/aspects/unknown");
        assert_eq!(paper.quads[0].2, WHITE);
        assert!(paper.texts.is_empty());
    }

    #[test]
    fn lines_lie_a_scaled_line_height_apart() {
        let mut paper = Paper::default();
        let lines = ["a", "b"].map(|line| letters(line.to_owned(), false));
        write(&mut paper, &lines, [11.0, 38.0], LIFT, 0.5);
        let places: Vec<_> = paper.texts.iter().map(|(at, _)| *at).collect();
        assert_eq!(places, [[11.0, 38.0], [11.0, 42.5]]);
    }

    #[test]
    fn a_square_faces_the_player() {
        let mut paper = Paper::default();
        square(&mut paper, PARCHMENT, [64.0; 2], 71.0, WHITE);
        let [a, b, c, _] = paper.quads[0].1;
        assert_eq!(a, [-7.0, -7.0, 0.0]);
        // The z of the normal: the player looks from negative z.
        let z = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(z < 0.0);
    }

    #[test]
    fn the_parchment_is_there() {
        let path = PARCHMENT.trim_start_matches("thaumrust_3:");
        let file = format!(
            "{}/../content/assets/thaumrust_3/textures/{path}.png",
            env!("CARGO_MANIFEST_DIR")
        );
        assert!(std::path::Path::new(&file).exists(), "{file}");
    }
}
