use crate::items::wand_vis::CastingWand;

pub const RESULT_AT: [f32; 2] = [124.0, 28.0];

pub const SCALE: f32 = 0.5;

const CENTRE: f32 = 132.0;
const COST_Y: f32 = 49.0;
const CHARGE_Y: f32 = 77.0;
const WARNING_Y: f32 = 82.0;

const CHARGE_COLOR: u32 = 0xFFFF_FFFF;
const COST_COLOR: u32 = 0xFFEE_EEEE;
const WARNING_COLOR: u32 = 0xFFEE_6E6E;

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    pub y: f32,
    pub color: u32,
    pub shadow: bool,
}

impl Line {
    pub fn at(&self, width: f32) -> [f32; 2] {
        [CENTRE - (width / 2.0).floor() * SCALE, self.y]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    pub lines: Vec<Line>,

    pub result: bool,
}

pub fn overlay(wand: CastingWand, charge: i32, cost: Option<i32>) -> Overlay {
    let vis = |vis: i32, y, color| {
        (vis > 0).then(|| Line {
            text: format!("{vis} vis"),
            y,
            color,
            shadow: true,
        })
    };
    let result = cost.is_some_and(|cost| charge < cost);
    let warning = result.then(|| Line {
        text: if cost > Some(wand.max_vis()) {
            "This wand is too weak".into()
        } else {
            "Insufficient charge".into()
        },
        y: WARNING_Y,
        color: WARNING_COLOR,
        shadow: false,
    });
    let charge = vis(charge, CHARGE_Y, CHARGE_COLOR);
    let cost = cost.and_then(|cost| vis(cost, COST_Y, COST_COLOR));
    Overlay {
        lines: [charge, warning, cost].into_iter().flatten().collect(),
        result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAND: CastingWand = CastingWand::Apprentice;

    fn texts(overlay: &Overlay) -> Vec<(&str, f32)> {
        let lines = overlay.lines.iter();
        lines.map(|line| (line.text.as_str(), line.y)).collect()
    }

    #[test]
    fn an_empty_wand_without_a_recipe_shows_nothing() {
        let shown = overlay(WAND, 0, None);
        assert!(shown.lines.is_empty() && !shown.result);
    }

    #[test]
    fn a_wand_that_can_pay_shows_charge_and_cost() {
        for charge in [10, 30] {
            let shown = overlay(WAND, charge, Some(10));
            let text = format!("{charge} vis");
            assert_eq!(texts(&shown), [(text.as_str(), 77.0), ("10 vis", 49.0)]);
            assert!(!shown.result);
            assert!(shown.lines.iter().all(|line| line.shadow));
        }
    }

    #[test]
    fn too_little_charge_warns_and_shows_the_result() {
        let shown = overlay(WAND, 0, Some(WAND.max_vis()));
        assert_eq!(
            texts(&shown),
            [("Insufficient charge", 82.0), ("50 vis", 49.0)]
        );
        assert!(shown.result);
        assert_eq!(shown.lines[0].color, 0xFFEE_6E6E);
        assert!(!shown.lines[0].shadow);
    }

    #[test]
    fn a_cost_over_the_wands_most_says_so() {
        let shown = overlay(WAND, 50, Some(51));
        let expected = [
            ("50 vis", 77.0),
            ("This wand is too weak", 82.0),
            ("51 vis", 49.0),
        ];
        assert_eq!(texts(&shown), expected);
        assert!(shown.result);
    }

    #[test]
    fn a_free_recipe_shows_no_cost() {
        assert_eq!(texts(&overlay(WAND, 5, Some(0))), [("5 vis", 77.0)]);
    }

    #[test]
    fn lines_are_centred_on_whole_pixels() {
        let line = &overlay(WAND, 5, None).lines[0];
        assert_eq!(line.at(30.0), [124.5, 77.0]);
        assert_eq!(line.at(31.0), [124.5, 77.0]);
    }

    #[test]
    fn the_result_lies_a_pixel_above_the_output_slot() {
        use crate::arcane_worktable::{OUTPUT, places};
        let [x, y] = places()[OUTPUT];
        assert_eq!(RESULT_AT, [x, y - 1.0]);
    }
}
