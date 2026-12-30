//! What the arcane bore's screen shows beside its two slots (`GuiArcaneBore`): the mark of a nearly broken tool and
//! the half-size text about what the tools give the bore. The layout is in `arcane_bore`.

use crate::arcane_bore::{Stats, Wear, level_of};

/// The mark in the screen's picture, `[x, y, width, height]`.
pub const MARK: [f32; 4] = [184.0, 0.0, 16.0, 16.0];

/// Where the text starts, and its size; a [`Line`]'s own place is in its small units.
pub const TEXT_AT: [f32; 2] = [112.0, 8.0];
pub const SCALE: f32 = 0.5;

/// The radius of the hole without Potency (`TileArcaneBore.maxRadius`).
pub const RADIUS: u32 = 2;

pub const CORE_PICKAXE: &str = "thaumrust_3:pickaxe_of_the_core";
pub const SILK_TOUCH: &str = "minecraft:silk_touch";

const WHITE: u32 = 0xFFFF_FFFF;
const CLUSTERS: u32 = 0xFFC0_C0C0;
const FORTUNE: u32 = 0xFFEE_C64A;
const SILK: u32 = 0xFF80_80FF;

/// The height of a line of the properties.
const STEP: f32 = 9.0;

/// Whether a slot has the mark: its tool has one use left, or cannot wear at all. An empty slot has none.
pub fn marked(tool: Option<Wear>) -> bool {
    tool.is_some_and(Wear::nearly_broken)
}

/// A line of the text, drawn with a shadow.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    /// In half-size units from [`TEXT_AT`].
    pub at: [f32; 2],
    /// 0xAARRGGBB.
    pub color: u32,
}

impl Line {
    /// Its place on the panel.
    pub fn place(&self) -> [f32; 2] {
        std::array::from_fn(|axis| TEXT_AT[axis] + self.at[axis] * SCALE)
    }
}

/// How many blocks wide the hole is.
pub fn width(area: u32) -> u32 {
    1 + (area + RADIUS) * 2
}

/// The text for the tools in the slots: their enchantments, and whether the pickaxe is the one of the core.
pub fn lines(wand: &[(String, u32)], pickaxe: &[(String, u32)], core: bool) -> Vec<Line> {
    let stats = Stats::of(wand, pickaxe);
    let line = |text: String, at, color| Line { text, at, color };
    let mut lines = vec![
        line(format!("Width: {}", width(stats.area)), [0.0, 0.0], WHITE),
        line(format!("Speed: +{}", stats.speed), [0.0, 10.0], WHITE),
        line("Other properties:".into(), [0.0, 24.0], WHITE),
    ];
    let properties = [
        (core, "Native Clusters".to_string(), CLUSTERS),
        (
            stats.fortune > 0,
            format!("Fortune {}", stats.fortune),
            FORTUNE,
        ),
        (
            level_of(pickaxe, SILK_TOUCH) > 0,
            "Silk Touch".to_string(),
            SILK,
        ),
    ];
    let mut top = 34.0;
    for (_, text, color) in properties.into_iter().filter(|(applies, ..)| *applies) {
        lines.push(line(text, [4.0, top], color));
        top += STEP;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arcane_bore::{EFFICIENCY, FORTUNE as FORTUNE_ID, POTENCY, WAND_FORTUNE};

    fn enchanted(list: &[(&str, u32)]) -> Vec<(String, u32)> {
        list.iter().map(|(id, n)| (id.to_string(), *n)).collect()
    }

    fn texts(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|line| line.text.as_str()).collect()
    }

    #[test]
    fn the_mark_is_on_a_tool_with_one_use_left() {
        let tool = |damage| Some(Wear { damage, max: 100 });
        assert!(!marked(None));
        assert!(!marked(tool(98)));
        assert!(marked(tool(99)));
        assert!(marked(Some(Wear { damage: 0, max: 0 })));
    }

    #[test]
    fn empty_slots_show_the_plain_bore() {
        let lines = lines(&[], &[], false);
        assert_eq!(
            texts(&lines),
            ["Width: 5", "Speed: +0", "Other properties:"]
        );
        let places: Vec<_> = lines.iter().map(Line::place).collect();
        assert_eq!(places, [[112.0, 8.0], [112.0, 13.0], [112.0, 20.0]]);
    }

    #[test]
    fn every_property_has_its_own_line() {
        let wand = enchanted(&[(POTENCY, 3), (WAND_FORTUNE, 2)]);
        let pickaxe = enchanted(&[(EFFICIENCY, 5), (FORTUNE_ID, 1), (SILK_TOUCH, 1)]);
        let lines = lines(&wand, &pickaxe, true);
        assert_eq!(
            texts(&lines),
            [
                "Width: 11",
                "Speed: +5",
                "Other properties:",
                "Native Clusters",
                "Fortune 2",
                "Silk Touch"
            ]
        );
        let tops: Vec<f32> = lines[3..].iter().map(|line| line.at[1]).collect();
        assert_eq!(tops, [34.0, 43.0, 52.0]);
        assert_eq!(lines[4].color & 0xFF_FFFF, 15_648_330);
    }

    #[test]
    fn a_property_that_is_missing_leaves_no_gap() {
        let pickaxe = enchanted(&[(SILK_TOUCH, 1)]);
        let shown = lines(&[], &pickaxe, false);
        assert_eq!(shown.len(), 4);
        assert_eq!(shown[3].place(), [114.0, 25.0]);
        // Silk touch counts on the pickaxe only.
        assert_eq!(lines(&pickaxe, &[], false).len(), 3);
    }
}
