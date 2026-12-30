//! What the infusion altar's screen shows over its panel (`GuiInfusionWorkbench`): the aspects an infusion needs, and
//! the texts and the dim result of the arcane worktable's screen at the places this panel has for them.

use crate::arcane_worktable_screen::{self as worktable, Line, Overlay};
use crate::aspects::aspect::Aspect;
use crate::items::wand_vis::CastingWand;

/// Where the result is shown while the wand cannot pay: on the empty output slot.
pub const RESULT_AT: [f32; 2] = [132.0, 28.0];

/// This panel's right column lies 8 to the right of the worktable's.
const COLUMN_SHIFT: f32 = 8.0;
const WARNING_Y: f32 = 85.0;

const ICON: f32 = 16.0;
const ICONS_X: f32 = 24.0;
const ICONS_Y: f32 = 72.0;
/// The row is centred as if it had room for this many.
const ICONS_ROOM: f32 = 5.0;

/// The top left on the panel of aspect `n` of a recipe with `count` of them.
pub fn icon_at(n: usize, count: usize) -> [f32; 2] {
    let left = ICONS_X + ICON * n as f32 + (ICONS_ROOM - count as f32) * ICON / 2.0;
    [left, ICONS_Y]
}

/// How solid aspect `n` is drawn. One without a source that holds enough pulses faintly, each a little after the one
/// before it.
pub fn opacity(found: bool, ticks: i64, n: usize) -> f32 {
    if found {
        return 1.0;
    }
    let phase = (ticks as f64 - n as f64 * 10.0) / 8.0;
    phase.sin() as f32 * 0.125 + 0.25
}

/// The aspect under the point `at` of the panel, of a recipe with these, in the order they are drawn.
pub fn hovered(aspects: &[Aspect], at: [f32; 2]) -> Option<Aspect> {
    let over = |n| {
        let [left, top] = icon_at(n, aspects.len());
        (left..left + ICON).contains(&at[0]) && (top..top + ICON).contains(&at[1])
    };
    let mut icons = aspects.iter().enumerate();
    icons.find(|(n, _)| over(*n)).map(|(_, aspect)| *aspect)
}

/// The texts, and whether the dim result shows, with this wand on the altar. `cost` is the player's price of the
/// arcane recipe or infusion in the grid, None without one whose research the player has.
pub fn overlay(wand: CastingWand, charge: i32, cost: Option<i32>) -> Overlay {
    let mut shown = worktable::overlay(wand, charge, cost);
    // The warning is the only line without a shadow, and the only one at another height here.
    for line in shown.lines.iter_mut().filter(|line| !line.shadow) {
        line.y = WARNING_Y;
    }
    shown
}

/// The top left on the panel of a line of [`overlay`], `width` wide at full size.
pub fn line_at(line: &Line, width: f32) -> [f32; 2] {
    let [x, y] = line.at(width);
    [x + COLUMN_SHIFT, y]
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAND: CastingWand = CastingWand::Apprentice;

    #[test]
    fn the_row_of_aspects_is_centred() {
        assert_eq!(icon_at(0, 1), [56.0, 72.0]);
        assert_eq!([icon_at(0, 2), icon_at(1, 2)], [[48.0, 72.0], [64.0, 72.0]]);
        assert_eq!([icon_at(0, 5), icon_at(4, 5)], [[24.0, 72.0], [88.0, 72.0]]);
    }

    #[test]
    fn a_found_aspect_is_solid_and_a_missing_one_pulses_faintly() {
        assert_eq!(opacity(true, 7, 0), 1.0);
        assert_eq!(opacity(false, 0, 0), 0.25);
        let (mut least, mut most) = (1.0f32, 0.0f32);
        for ticks in 0..200 {
            let now = opacity(false, ticks, 0);
            (least, most) = (least.min(now), most.max(now));
            // The next one is 10 ticks behind.
            assert_eq!(opacity(false, ticks + 10, 1), now);
        }
        assert!((0.125..0.13).contains(&least) && (0.37..=0.375).contains(&most));
    }

    #[test]
    fn the_mouse_finds_the_aspect_it_is_on() {
        let two = [Aspect::Crystal, Aspect::Vision];
        assert_eq!(hovered(&two, [48.0, 72.0]), Some(Aspect::Crystal));
        assert_eq!(hovered(&two, [63.9, 87.9]), Some(Aspect::Crystal));
        assert_eq!(hovered(&two, [64.0, 80.0]), Some(Aspect::Vision));
        for beside in [[47.9, 80.0], [80.0, 80.0], [50.0, 71.9], [50.0, 88.0]] {
            assert_eq!(hovered(&two, beside), None, "{beside:?}");
        }
        assert_eq!(hovered(&[], [56.0, 80.0]), None);
    }

    #[test]
    fn the_texts_are_where_this_panel_has_them() {
        let shown = overlay(WAND, 50, Some(51));
        let lines: Vec<_> = shown
            .lines
            .iter()
            .map(|line| (line.text.as_str(), line_at(line, 20.0)))
            .collect();
        let expected = [
            ("50 vis", [135.0, 77.0]),
            ("This wand is too weak", [135.0, 85.0]),
            ("51 vis", [135.0, 49.0]),
        ];
        assert_eq!(lines, expected);
        assert!(shown.result);
        let empty = overlay(WAND, 5, Some(6));
        assert_eq!(empty.lines[1].text, "Insufficient charge");
        assert!(!overlay(WAND, 6, Some(6)).result);
    }

    #[test]
    fn the_dim_result_lies_on_the_output_slot() {
        use crate::infusion_altar::{OUTPUT, places};
        assert_eq!(RESULT_AT, places()[OUTPUT]);
    }
}
