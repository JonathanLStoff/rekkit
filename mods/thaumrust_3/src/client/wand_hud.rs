//! The vis bar beside the hotbar while a casting wand is in hand (`GUITicker#renderCastingWandHud`).
//! The Wand of Equal Trade's block is placed by `items::swap_queue`.

/// The bar's length and height.
const LENGTH: i32 = 80;
const THICK: f32 = 8.0;
/// The rows of the particle sheet with the full and the empty bar.
const FULL_ROW: f32 = 248.0;
const EMPTY_ROW: f32 = 240.0;
/// The texts are drawn at this scale.
pub const TEXT_SCALE: f32 = 0.5;

/// The highest thing over the right half of the hotbar, which the bar makes way for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Above {
    /// Creative: nothing.
    Nothing,
    Food,
    Air,
}

impl Above {
    pub fn new(creative: bool, under_water: bool) -> Self {
        match (creative, under_water) {
            (true, _) => Self::Nothing,
            (false, true) => Self::Air,
            (false, false) => Self::Food,
        }
    }

    fn rise(self) -> f32 {
        match self {
            Self::Nothing => 6.0,
            Self::Food => 20.0,
            Self::Air => 29.0,
        }
    }
}

/// The top left of the bar on a GUI of this size.
pub fn place([width, height]: [f32; 2], above: Above) -> [f32; 2] {
    let x = (width / 2.0).floor() + 10.0;
    [x, height - 28.5 - above.rise()]
}

/// How much of the bar is full, in whole pixels.
pub fn filled(vis: i32, max: i32) -> i32 {
    let length = vis as f32 / max as f32 * LENGTH as f32;
    (length as i32).clamp(0, LENGTH)
}

/// A part of the bar, both as `[x, y, w, h]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// On the particle sheet.
    pub from: [f32; 4],
    /// On the GUI.
    pub to: [f32; 4],
}

/// The full part of the bar at `at` and the rest of it, without empty ones.
pub fn bar([x, y]: [f32; 2], filled: i32) -> impl Iterator<Item = Piece> {
    let full = filled as f32;
    let rest = (LENGTH - filled) as f32;
    [(0.0, FULL_ROW, full), (full, EMPTY_ROW, rest)]
        .into_iter()
        .filter(|(_, _, width)| *width > 0.0)
        .map(move |(start, row, width)| Piece {
            from: [start, row, width, THICK],
            to: [x + start, y, width, THICK],
        })
}

pub fn vis_text(vis: i32) -> String {
    format!("{vis} vis")
}

/// What worn gear takes off, in percent; None for nothing.
pub fn discount_text(discount: i32) -> Option<String> {
    (discount > 0).then(|| format!("-{discount}%"))
}

/// Where the vis goes, in the middle of the bar at `at`. `width` is the text's at full size.
pub fn vis_place([x, y]: [f32; 2], width: f32) -> [f32; 2] {
    [x + 40.0 - (width / 2.0).floor() * TEXT_SCALE, y + 2.0]
}

/// Where the discount goes, ending near the right end of the bar.
pub fn discount_place([x, y]: [f32; 2], width: f32) -> [f32; 2] {
    [x + 40.0 + (75.0 - width) * TEXT_SCALE, y + 2.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_as_long_as_the_share_of_vis() {
        for (vis, max, length) in [
            (0, 50, 0),
            (1, 50, 1),
            (25, 50, 40),
            (50, 50, 80),
            // 79.68, cut off.
            (249, 250, 79),
            (12, 1000, 0),
            (13, 1000, 1),
            (1000, 1000, 80),
            (60, 50, 80),
            (-1, 50, 0),
        ] {
            assert_eq!(filled(vis, max), length, "{vis}/{max}");
        }
    }

    #[test]
    fn the_full_part_grows_rightward_over_the_rest() {
        let pieces = |filled| bar([100.0, 50.0], filled).collect::<Vec<_>>();
        let piece = |row, start, width| Piece {
            from: [start, row, width, 8.0],
            to: [100.0 + start, 50.0, width, 8.0],
        };
        assert_eq!(pieces(0), [piece(240.0, 0.0, 80.0)]);
        assert_eq!(pieces(80), [piece(248.0, 0.0, 80.0)]);
        let split = [piece(248.0, 0.0, 30.0), piece(240.0, 30.0, 50.0)];
        assert_eq!(pieces(30), split);
    }

    #[test]
    fn the_bar_makes_way_for_food_and_air() {
        let at = |creative, water| place([427.0, 240.0], Above::new(creative, water));
        assert_eq!(at(true, false), [223.0, 205.5]);
        assert_eq!(at(true, true), [223.0, 205.5]);
        assert_eq!(at(false, false), [223.0, 191.5]);
        assert_eq!(at(false, true), [223.0, 182.5]);
    }

    #[test]
    fn texts_lie_on_the_bar() {
        assert_eq!(vis_text(25), "25 vis");
        assert_eq!(vis_place([100.0, 50.0], 31.0), [132.5, 52.0]);
        assert_eq!(discount_place([100.0, 50.0], 15.0), [170.0, 52.0]);
    }

    #[test]
    fn only_a_discount_above_none_is_shown() {
        assert_eq!(discount_text(0), None);
        assert_eq!(discount_text(5).as_deref(), Some("-5%"));
    }
}
