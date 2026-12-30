//! What the Goggles of Revealing show at the bottom left: the nearest node's level, base, flux
//! word and gauge (`GUITicker#renderGogglesHUD`).

use super::nodes::{KnownNode, Previous};

/// The gauge's height when full, at twice the base level.
const GAUGE: i16 = 48;
const WHITE: u32 = 0xFF_FFFF;

/// A line of text with a shadow.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    pub at: [f32; 2],
    /// 0xRRGGBB.
    pub color: u32,
}

/// A piece of the 256 pixel particle sheet, drawn at its own size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub from: [f32; 2],
    pub at: [f32; 2],
    pub size: [f32; 2],
}

/// The whole read-out, in GUI pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Readout {
    pub lines: [Line; 2],
    /// In drawing order.
    pub pieces: Vec<Piece>,
}

/// The word for an amount of flux and its colour.
pub fn flux_word(flux: i16) -> (&'static str, u32) {
    match flux {
        ..=0 => ("None", 0x88_8888),
        1..=50 => ("Minimal", 0x88_88AA),
        51..=150 => ("Moderate", 0xAA_8888),
        151..=500 => ("High", 0xFF_8888),
        _ => ("Dangerous", 0xFF_1111),
    }
}

/// The gauge's height in whole pixels. The original lets it grow out of its frame; ours stops at
/// the top.
pub fn gauge_height(level: i16, base: i16) -> i16 {
    let full = f32::from(base) * 2.0;
    let height = f32::from(level) / full * f32::from(GAUGE);
    (height as i16).clamp(0, GAUGE)
}

/// The read-out of `node` on a GUI `height` pixels high. `millis` is any running clock.
pub fn readout(node: &KnownNode, before: Previous, height: f32, millis: u64) -> Readout {
    let (word, color) = flux_word(node.flux);
    let lines = [
        Line {
            text: format!("A: {}/{}", node.level, node.base_level),
            at: [18.0, height - 28.0],
            color: WHITE,
        },
        Line {
            text: format!("F: {word}"),
            at: [18.0, height - 18.0],
            color,
        },
    ];

    let mut pieces = Vec::with_capacity(4);
    let gauge = gauge_height(node.level, node.base_level);
    if gauge > 0 {
        let gauge = f32::from(gauge);
        pieces.push(Piece {
            from: [224.0, f32::from(GAUGE) - gauge],
            at: [6.0, height - 9.0 - gauge],
            size: [8.0, gauge],
        });
    }
    pieces.push(Piece {
        from: [240.0, 0.0],
        at: [5.0, height - 61.0],
        size: [10.0, 56.0],
    });
    if node.level != before.level {
        let column = if node.level > before.level {
            208.0
        } else {
            216.0
        };
        pieces.push(Piece {
            from: [column, 0.0],
            at: [6.0, height - 37.0],
            size: [8.0, 8.0],
        });
    }
    if node.flux > before.flux {
        let frame = (millis % 700 / 50) as f32;
        let step = (millis % 1250 / 50) as f32;
        pieces.push(Piece {
            from: [16.0 * frame, 32.0],
            at: [2.0, height - 65.0 + 2.0 * step],
            size: [16.0, 16.0],
        });
    }
    Readout { lines, pieces }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHT: f32 = 240.0;
    const FRAME: Piece = piece([240.0, 0.0], [5.0, 179.0], [10.0, 56.0]);

    const fn piece(from: [f32; 2], at: [f32; 2], size: [f32; 2]) -> Piece {
        Piece { from, at, size }
    }

    /// A node of base 100 with `level` and `flux`, which had `before` of each.
    fn show(level: i16, flux: i16, before: (i16, i16), millis: u64) -> Readout {
        let node = KnownNode {
            key: 1,
            pos: [0.0; 3],
            dimension: 0,
            level,
            base_level: 100,
            flux,
            locked: false,
            kind: 0,
        };
        let before = Previous {
            level: before.0,
            flux: before.1,
        };
        readout(&node, before, HEIGHT, millis)
    }

    #[test]
    fn flux_words_change_above_their_limits() {
        for (flux, word, color) in [
            (0, "None", 0x88_8888),
            (1, "Minimal", 0x88_88AA),
            (50, "Minimal", 0x88_88AA),
            (51, "Moderate", 0xAA_8888),
            (150, "Moderate", 0xAA_8888),
            (151, "High", 0xFF_8888),
            (500, "High", 0xFF_8888),
            (501, "Dangerous", 0xFF_1111),
        ] {
            assert_eq!(flux_word(flux), (word, color), "{flux}");
        }
    }

    #[test]
    fn gauge_is_full_at_twice_the_base_and_no_higher() {
        for (level, base, height) in [
            (0, 100, 0),
            (25, 100, 6),
            // 7.92, cut off.
            (33, 100, 7),
            (100, 100, 24),
            (200, 100, 48),
            (900, 100, 48),
            (i16::MAX, i16::MAX, 24),
            (5, 0, 48),
            (0, 0, 0),
            (-5, 100, 0),
        ] {
            assert_eq!(gauge_height(level, base), height, "{level}/{base}");
        }
    }

    #[test]
    fn a_steady_node_shows_its_words_gauge_and_frame() {
        let shown = show(100, 60, (100, 60), 0);
        let [level, flux] = &shown.lines;
        assert_eq!((level.text.as_str(), level.color), ("A: 100/100", WHITE));
        assert_eq!(level.at, [18.0, 212.0]);
        assert_eq!((flux.text.as_str(), flux.color), ("F: Moderate", 0xAA_8888));
        assert_eq!(flux.at, [18.0, 222.0]);
        let gauge = piece([224.0, 24.0], [6.0, 207.0], [8.0, 24.0]);
        assert_eq!(shown.pieces, [gauge, FRAME]);
    }

    #[test]
    fn an_empty_node_has_a_frame_without_a_gauge() {
        assert_eq!(show(0, 0, (0, 0), 0).pieces, [FRAME]);
    }

    #[test]
    fn the_arrow_tells_a_rise_from_a_fall() {
        let arrow = |before| show(100, 0, (before, 0), 0).pieces.get(2).copied();
        let at = |column| Some(piece([column, 0.0], [6.0, 203.0], [8.0, 8.0]));
        assert_eq!(arrow(99), at(208.0));
        assert_eq!(arrow(101), at(216.0));
        assert_eq!(arrow(100), None);
    }

    #[test]
    fn a_bubble_sinks_only_while_flux_rises() {
        let bubble = |before, millis| {
            let shown = show(100, 10, (100, before), millis);
            shown.pieces.get(2).copied()
        };
        let at = |x, y| Some(piece([x, 32.0], [2.0, y], [16.0, 16.0]));
        assert_eq!(bubble(9, 0), at(0.0, 175.0));
        assert_eq!(bubble(9, 50), at(16.0, 177.0));
        assert_eq!(bubble(9, 699), at(208.0, 201.0));
        // The frames start again after 0.7 s, the way down after 1.25 s.
        assert_eq!(bubble(9, 700), at(0.0, 203.0));
        assert_eq!(bubble(9, 1249), at(160.0, 223.0));
        assert_eq!(bubble(9, 1250), at(176.0, 175.0));
        assert_eq!(bubble(10, 0), None);
        assert_eq!(bubble(11, 0), None);
    }
}
