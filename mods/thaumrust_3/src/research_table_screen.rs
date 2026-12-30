//! What the research table's screen shows over its panel (`GuiResearchTable`): the button, the switch and the offered
//! aspects, the notes' aspects with their lines, and the parchment. The slots, the buttons' places and what they do are in `research_table`.

use rekkit_core::util::XorShift64;

use crate::aspects::aspect::Aspect;
use crate::research::list::ResearchList;
use crate::research::notes::Note;
use crate::research_table::{Button, OFFERS, Offer, Offered};

/// Left and top in the panel's picture of the research button's look.
pub const fn research_from(usable: bool) -> [f32; 2] {
    [241.0, if usable { 0.0 } else { 15.0 }]
}

/// The same for the switch.
pub const fn switch_from(thorough: bool) -> [f32; 2] {
    [if thorough { 87.0 } else { 109.0 }, 246.0]
}

/// The middle of the switch's word, and its top.
pub const LABEL: [f32; 2] = [65.0, 142.0];
pub const LABEL_SCALE: f32 = 0.65;
pub const LABEL_COLOR: u32 = 0xFFAE_AEAE;

/// The word under the switch while the mouse is on it.
pub fn label(mouse: [f32; 2], thorough: bool) -> Option<&'static str> {
    let on = Button::at(mouse, false) == Some(Button::Switch);
    on.then_some(if thorough { "Thorough" } else { "Cursory" })
}

/// Where a word of this unscaled width starts; the original halves it in whole pixels.
pub fn label_left(width: f32) -> f32 {
    LABEL[0] - (width / 2.0).floor() * LABEL_SCALE
}

/// Width and height of an aspect.
const ICON: f32 = 16.0;

/// The top left of an offered aspect.
pub fn offer_place(index: usize) -> [f32; 2] {
    [48.0, 32.0 + ICON * index as f32]
}

/// The offered aspect under the mouse.
pub fn offer_at(offered: &Offered, [x, y]: [f32; 2]) -> Option<Offer> {
    let index = (0..OFFERS).find(|&index| {
        let [left, top] = offer_place(index);
        (left..left + ICON).contains(&x) && (top..top + ICON).contains(&y)
    })?;
    offered[index]
}

/// The bonus as it is written: the nearest whole number, a half up.
pub fn shown_bonus(bonus: f32) -> i32 {
    (bonus + 0.5).floor() as i32
}

const FAINT_FROM: u8 = 10;
const FAINT: f32 = 0.15;

/// How opaque an offered aspect is that failed so often on the notes in the table.
pub fn opacity(failed: u8) -> f32 {
    if failed >= FAINT_FROM { FAINT } else { 1.0 }
}

/// An aspect's tooltip: its name in aqua, its meaning in grey.
pub fn aspect_lines(aspect: Aspect) -> [String; 2] {
    [
        format!("\u{a7}b{}", aspect.name()),
        format!("\u{a7}7{}", aspect.meaning()),
    ]
}

/// The point the notes' aspects lie around.
const CENTRE: [i32; 2] = [167, 76];
/// How far from it an aspect lies that has no progress, and how much farther a finished one.
const NEAREST: f32 = 15.0;
const REACH: f32 = 40.0;
/// Half the width of an aspect, and its width.
const HALF_ICON: i32 = 8;
const ICON_SIZE: i32 = 16;
/// From this progress of its own on the player can tell which aspect it is,
const RECOGNISED: f32 = 0.3;
/// or from this total on.
const ALL_RECOGNISED: f32 = 0.75;
/// From this total on the aspects without progress show too, and the parchment can be read.
const HALF_DONE: f32 = 0.5;
/// Above this progress of its own the tooltip tells the percentage.
const PERCENT_ABOVE: f32 = 0.333_332;

/// One aspect of the notes in the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoteAspect {
    /// `Unknown` while the player cannot tell which it is.
    pub aspect: Aspect,
    /// Its top left.
    pub at: [i32; 2],
    /// 0 for one that is not recognised: it lies nearest, and its lines shake the most.
    pub progress: f32,
}

impl NoteAspect {
    fn middle(&self) -> [i32; 2] {
        self.at.map(|at| at + HALF_ICON)
    }

    pub fn tooltip(&self) -> Vec<String> {
        let mut lines = aspect_lines(self.aspect).to_vec();
        if self.progress > PERCENT_ABOVE {
            let percent = (self.progress * 100.0) as i32;
            lines.push(format!("\u{a7}7{percent}% complete"));
        }
        lines
    }
}

/// The aspects that show, in the notes' order, clockwise from the top.
pub fn note_aspects(list: &ResearchList, note: &Note) -> Vec<NoteAspect> {
    let total = note.total_progress(list);
    let shown: Vec<(Aspect, f32)> = note
        .counts()
        .iter()
        .map(|&(aspect, _)| (aspect, note.aspect_progress(list, aspect)))
        .filter(|&(_, progress)| progress > 0.0 || total >= HALF_DONE)
        .map(|(aspect, progress)| {
            if progress >= RECOGNISED || total >= ALL_RECOGNISED {
                (aspect, progress)
            } else {
                (Aspect::Unknown, 0.0)
            }
        })
        .collect();
    // Whole degrees, as in the original.
    let slice = 360 / shown.len().max(1);
    (0..)
        .zip(shown)
        .map(|(index, (aspect, progress))| {
            let angle = ((index * slice) as f32 - 90.0).to_radians();
            let distance = NEAREST + REACH * progress;
            let along = |centre: i32, part: f32| (centre as f32 + part * distance) as i32;
            NoteAspect {
                aspect,
                at: [along(CENTRE[0], angle.cos()), along(CENTRE[1], angle.sin())]
                    .map(|middle| middle - HALF_ICON),
                progress,
            }
        })
        .collect()
}

/// The aspect under the mouse; the last one lies on top.
pub fn note_aspect_at(aspects: &[NoteAspect], mouse: [f32; 2]) -> Option<&NoteAspect> {
    aspects.iter().rev().find(|aspect| {
        (0..2).all(|axis| {
            let from = aspect.at[axis] as f32;
            (from..from + ICON_SIZE as f32).contains(&mouse[axis])
        })
    })
}

/// A straight piece of a line, one pixel of the display wide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub opacity: f32,
}

/// What the lines lie on: the panel's dark field.
const FIELD: [f32; 3] = [21.0, 14.0, 12.0];

impl Stroke {
    /// The colour, which wanders with the time in ticks. The original adds its light to the field; the engine's
    /// screens cannot, so the field's colour is in it: laid over the field it gives the same.
    pub fn color(&self, tick: u32) -> u32 {
        let wave = |place: i32, slowness: f32| {
            ((tick as f32 + place as f32) / slowness).sin() * 0.15 + 0.15
        };
        let light = [
            wave(self.to[0], 10.0),
            wave(self.from[0] + self.to[1], 11.0),
            wave(self.from[1], 12.0),
        ];
        let alpha = (self.opacity * 255.0).round() as u32;
        (0..3).fold(alpha, |color, part| {
            color << 8 | (FIELD[part] + light[part] * 255.0).round() as u32
        })
    }
}

const JOIN: f32 = 0.5;
const BOX: f32 = 1.0;
const BOX_SHAKE: f32 = 0.3;
/// A line that shakes no more than this is straight.
const STEADY: f32 = 0.01;

/// All lines of the notes at this moment: from the centre to each aspect and between each two of them, and a box
/// around each finished one. They shake anew each time, less with progress.
pub fn strokes(aspects: &[NoteAspect], total: f32, random: &mut XorShift64) -> Vec<Stroke> {
    let mut strokes = Vec::new();
    if aspects.len() > 1 {
        for (index, aspect) in aspects.iter().enumerate() {
            let shake = 1.0 - (aspect.progress + total) / 2.0;
            shaking(&mut strokes, CENTRE, aspect.middle(), shake, JOIN, random);
            if aspects.len() > 2 {
                for other in &aspects[index + 1..] {
                    let ends = [other.middle(), aspect.middle()];
                    shaking(&mut strokes, ends[0], ends[1], shake, JOIN, random);
                }
            }
        }
    }
    for aspect in aspects.iter().filter(|aspect| aspect.progress >= 1.0) {
        let [left, top] = aspect.at.map(|at| at - 1);
        let [right, bottom] = aspect.at.map(|at| at + ICON_SIZE + 1);
        for (from, to) in [
            ([left, top], [left, bottom]),
            ([left, top], [right, top]),
            ([right, top], [right, bottom]),
            ([left, bottom], [right, bottom]),
        ] {
            shaking(&mut strokes, from, to, BOX_SHAKE, BOX, random);
        }
    }
    strokes
}

/// One line in pieces of `1 / shake` pixels, whose joints lie up to a pixel off.
fn shaking(
    strokes: &mut Vec<Stroke>,
    from: [i32; 2],
    to: [i32; 2],
    shake: f32,
    opacity: f32,
    random: &mut XorShift64,
) {
    let across = [0, 1].map(|axis| to[axis] - from[axis]);
    let length = f64::from(across[0]).hypot(f64::from(across[1]));
    let pieces = length * f64::from(shake);
    let joints = if shake > STEADY {
        (pieces - 1.0).floor().max(0.0) as i32
    } else {
        0
    };
    let mut start = from;
    for joint in 1..=joints {
        let end = [0, 1].map(|axis| {
            let step = f64::from(across[axis]) / pieces;
            let off = random.below(2) as i32 - random.below(2) as i32;
            (f64::from(from[axis]) + step * f64::from(joint)) as i32 + off
        });
        strokes.push(Stroke {
            from: start,
            to: end,
            opacity,
        });
        start = end;
    }
    strokes.push(Stroke {
        from: start,
        to,
        opacity,
    });
}

/// The parchment's top left, and its edge before it is scaled.
pub const PARCHMENT_AT: [f32; 2] = [105.0, 14.0];
pub const PARCHMENT_SIZE: f32 = 256.0;
/// The scale of the text on it, on top of the parchment's own.
pub const PARCHMENT_TEXT_SCALE: f32 = 1.5;
pub const PARCHMENT_TEXT_LEFT: i32 = 22;
pub const PARCHMENT_TEXT_WRAP: i32 = 130;
pub const PARCHMENT_LINE: i32 = 9;
pub const PARCHMENT_INK: u32 = 0xFF00_0000;

/// The top of a text this wide in one line: it is centred about 80.
pub fn parchment_text_top(width: i32) -> i32 {
    80 - (width as f32 / PARCHMENT_TEXT_WRAP as f32 * (PARCHMENT_LINE as f32 / 2.0)) as i32
}

/// Whether the parchment is in the enchanting table's letters.
pub fn parchment_is_secret(total: f32) -> bool {
    total < HALF_DONE
}

/// How far the parchment is unrolled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parchment {
    scale: f32,
}

impl Parchment {
    const ROLLED: f32 = 0.05;
    const OPEN: f32 = 0.48;
    /// Where the mouse unrolls it, and the edge of that.
    const SPOT_AT: [f32; 2] = [103.0, 12.0];
    const SPOT: f32 = 17.0;

    pub const fn rolled() -> Self {
        Self {
            scale: Self::ROLLED,
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// One of the original's frames, of which this port counts 60 a second.
    pub fn step(&mut self, mouse: [f32; 2]) {
        let [x, y] = [0, 1].map(|axis| (mouse[axis] - Self::SPOT_AT[axis]).floor());
        let within = |edge: f32| x >= 0.0 && y >= 0.0 && x <= edge && y <= edge;
        if self.scale < Self::OPEN && within(Self::SPOT - 1.0) {
            self.scale = (self.scale * 1.25).min(Self::OPEN);
        }
        if self.scale > Self::ROLLED && !within(Self::SPOT * self.scale * 15.5) {
            self.scale = (self.scale * 0.75).max(Self::ROLLED);
        }
    }

    /// Whether it hides what is at this place.
    pub fn covers(&self, mouse: [f32; 2]) -> bool {
        let edge = PARCHMENT_SIZE * self.scale;
        (0..2).all(|axis| (0.0..edge).contains(&(mouse[axis] - PARCHMENT_AT[axis])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::entry::{Entry, Icon};

    const FOUR: &[(Aspect, i32)] = &[
        (Aspect::Fire, 10),
        (Aspect::Water, 10),
        (Aspect::Earth, 10),
        (Aspect::Wind, 10),
    ];
    const TABLE: &[Entry] = &[Entry::new(
        "FOUR",
        FOUR,
        0,
        0,
        Icon::Item("minecraft:stone"),
    )];

    fn notes(progress: [i32; 4]) -> (Vec<NoteAspect>, f32) {
        let list = ResearchList::build(&[TABLE], &[]).unwrap();
        let tags: Vec<u8> = FOUR.iter().map(|(aspect, _)| aspect.id()).collect();
        let saved = serde_json::json!({ "project": "FOUR", "tags": tags, "progress": progress });
        let note: Note = serde_json::from_value(saved).unwrap();
        (note_aspects(&list, &note), note.total_progress(&list))
    }

    fn names(progress: [i32; 4]) -> Vec<Aspect> {
        notes(progress).0.iter().map(|shown| shown.aspect).collect()
    }

    #[test]
    fn aspects_show_and_are_recognised_by_progress() {
        use Aspect::{Earth, Fire, Unknown, Water, Wind};
        assert_eq!(names([0; 4]), []);
        assert_eq!(names([2, 3, 0, 0]), [Unknown, Water]);
        assert_eq!(names([10, 9, 0, 0]), [Fire, Water]);
        // Half of all: the untouched ones show, but are not known.
        assert_eq!(names([10, 10, 0, 0]), [Fire, Water, Unknown, Unknown]);
        // Three quarters: all are known.
        assert_eq!(names([10, 10, 10, 0]), [Fire, Water, Earth, Wind]);
    }

    #[test]
    fn aspects_lie_farther_out_with_progress() {
        let places = |progress| -> Vec<[i32; 2]> {
            notes(progress).0.iter().map(|shown| shown.at).collect()
        };
        // Alone: above the centre, at 15 while unknown, at 55 when finished.
        assert_eq!(places([1, 0, 0, 0])[0][1], 76 - 15 - 8);
        assert_eq!(places([10, 0, 0, 0])[0][1], 76 - 55 - 8);
        let four = places([10; 4]);
        for (at, expected) in four
            .iter()
            .zip([[159, 13], [214, 68], [159, 123], [104, 68]])
        {
            for axis in 0..2 {
                assert!((at[axis] - expected[axis]).abs() <= 1, "{at:?}");
            }
        }
    }

    #[test]
    fn the_notes_tooltip_tells_the_percentage_above_a_third() {
        let lines = |progress| notes(progress).0[0].tooltip();
        assert_eq!(lines([3, 0, 0, 0]), aspect_lines(Aspect::Fire));
        assert_eq!(lines([1, 0, 0, 0]), aspect_lines(Aspect::Unknown));
        assert_eq!(lines([4, 0, 0, 0])[2], "§740% complete");
        assert_eq!(lines([10, 0, 0, 0])[2], "§7100% complete");
    }

    #[test]
    fn a_note_aspect_is_found_under_the_mouse() {
        let aspects = [[100, 50], [110, 50]].map(|at| NoteAspect {
            aspect: Aspect::Fire,
            at,
            progress: 0.0,
        });
        let at = |mouse| note_aspect_at(&aspects, mouse).map(|found| found.at[0]);
        assert_eq!(at([100.0, 50.0]), Some(100));
        assert_eq!(at([112.0, 65.9]), Some(110));
        assert_eq!(at([126.0, 50.0]), None);
        assert_eq!(at([112.0, 66.0]), None);
    }

    #[test]
    fn one_aspect_has_no_line_and_a_finished_one_a_box() {
        let mut random = XorShift64::new(1);
        let (one, total) = notes([5, 0, 0, 0]);
        assert_eq!(strokes(&one, total, &mut random), []);
        let (one, total) = notes([10, 0, 0, 0]);
        let boxed = strokes(&one, total, &mut random);
        assert!(!boxed.is_empty() && boxed.iter().all(|stroke| stroke.opacity == 1.0));
        let [left, top] = one[0].at;
        assert_eq!(boxed[0].from, [left - 1, top - 1]);
        assert_eq!(boxed.last().unwrap().to, [left + 17, top + 17]);
    }

    #[test]
    fn finished_notes_have_straight_joins() {
        let (four, total) = notes([10; 4]);
        let all = strokes(&four, total, &mut XorShift64::new(1));
        let joins = all.iter().filter(|stroke| stroke.opacity == 0.5).count();
        // Four from the centre, six between the aspects.
        assert_eq!(joins, 10);
        // Two aspects are not joined with each other.
        let (two, _) = notes([4, 4, 0, 0]);
        assert_eq!(strokes(&two, 1.6, &mut XorShift64::new(1)).len(), 2);
    }

    #[test]
    fn a_line_shakes_by_a_pixel_and_holds_together() {
        let mut line = Vec::new();
        let mut random = XorShift64::new(7);
        shaking(&mut line, [10, 10], [50, 10], 0.5, 0.5, &mut random);
        // 40 pixels at a half: 20 pieces.
        assert_eq!(line.len(), 20);
        assert_eq!((line[0].from, line[19].to), ([10, 10], [50, 10]));
        assert!(line.windows(2).all(|pair| pair[0].to == pair[1].from));
        assert!(line.iter().all(|stroke| (9..=11).contains(&stroke.to[1])));
        assert!(line.iter().any(|stroke| stroke.to[1] != 10));

        for (to, shake) in [([50, 10], 0.01), ([11, 10], 0.5), ([10, 10], 1.0)] {
            line.clear();
            shaking(&mut line, [10, 10], to, shake, 0.5, &mut random);
            assert_eq!(line.len(), 1);
        }
    }

    #[test]
    fn a_stroke_only_adds_light_to_the_field() {
        let stroke = Stroke {
            from: [0, 0],
            to: [0, 0],
            opacity: 0.5,
        };
        // No wave yet: 0.15 of each colour, 38.25 of 255.
        assert_eq!(stroke.color(0), 0x803B_3432);
        for tick in 0..200 {
            let color = stroke.color(tick).to_be_bytes();
            assert_eq!(color[0], 0x80);
            for (part, field) in color[1..].iter().zip([21, 14, 12]) {
                assert!((field..=field + 77).contains(part));
            }
        }
    }

    #[test]
    fn the_parchment_unrolls_and_rolls_up_again() {
        let near = |parchment: Parchment, scale: f32| (parchment.scale() - scale).abs() < 1e-6;
        let mut parchment = Parchment::rolled();
        let away = [90.0, 40.0];
        parchment.step(away);
        assert_eq!(parchment, Parchment::rolled());
        let spot = [105.0, 14.0];
        parchment.step(spot);
        assert!(near(parchment, 0.0625));
        for _ in 0..10 {
            parchment.step(spot);
        }
        assert!(near(parchment, 0.48));
        // It stays open under the mouse, over the whole sheet.
        parchment.step([220.0, 130.0]);
        assert!(near(parchment, 0.48));
        assert!(parchment.covers([220.0, 130.0]) && !parchment.covers([228.0, 130.0]));
        parchment.step(away);
        assert!(near(parchment, 0.36));
        for _ in 0..10 {
            parchment.step(away);
        }
        assert_eq!(parchment, Parchment::rolled());
        // Just outside the spot nothing opens.
        parchment.step([120.0, 14.0]);
        assert_eq!(parchment, Parchment::rolled());
    }

    #[test]
    fn the_parchments_text_is_centred_and_readable_from_half() {
        assert_eq!([0, 130, 1300].map(parchment_text_top), [80, 76, 35]);
        assert!(parchment_is_secret(0.49) && !parchment_is_secret(0.5));
    }

    #[test]
    fn the_pictures_follow_the_state() {
        assert_eq!(research_from(true), [241.0, 0.0]);
        assert_eq!(research_from(false), [241.0, 15.0]);
        assert_eq!(switch_from(false), [109.0, 246.0]);
        assert_eq!(switch_from(true), [87.0, 246.0]);
    }

    #[test]
    fn the_switch_is_named_only_under_the_mouse() {
        assert_eq!(label([51.0, 130.0], false), Some("Cursory"));
        assert_eq!(label([79.9, 136.9], true), Some("Thorough"));
        for off in [[50.9, 130.0], [80.0, 130.0], [51.0, 137.0], [80.0, 45.0]] {
            assert_eq!(label(off, true), None);
        }
        assert_eq!(label_left(41.0), 65.0 - 20.0 * 0.65);
    }

    #[test]
    fn an_offer_is_found_under_the_mouse() {
        let offer = |aspect| {
            Some(Offer {
                aspect,
                amount: 2,
                bonus: 0.0,
            })
        };
        let offered = [offer(Aspect::Fire), offer(Aspect::Metal), None, None, None];
        let at = |mouse| offer_at(&offered, mouse).map(|offer| offer.aspect);
        assert_eq!(at([48.0, 32.0]), Some(Aspect::Fire));
        assert_eq!(at([63.9, 47.9]), Some(Aspect::Fire));
        assert_eq!(at([48.0, 48.0]), Some(Aspect::Metal));
        for none in [[47.9, 32.0], [64.0, 32.0], [48.0, 31.9], [50.0, 64.0]] {
            assert_eq!(at(none), None);
        }
        assert_eq!(offer_place(4), [48.0, 96.0]);
    }

    #[test]
    fn ten_failures_make_an_aspect_faint() {
        assert_eq!([0, 9, 10, 107].map(opacity), [1.0, 1.0, 0.15, 0.15]);
    }

    #[test]
    fn a_bonus_is_rounded() {
        assert_eq!([0.49, 0.5, 1.4, 5.0].map(shown_bonus), [0, 1, 1, 5]);
    }

    #[test]
    fn the_tooltip_has_the_name_and_the_meaning() {
        let aspect = Aspect::Fire;
        let [name, meaning] = aspect_lines(aspect);
        assert_eq!(name, format!("§b{}", aspect.name()));
        assert_eq!(meaning, format!("§7{}", aspect.meaning()));
    }
}
