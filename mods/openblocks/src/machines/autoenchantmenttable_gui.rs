//! The auto enchanting table's screen (`GuiAutoEnchantmentTable`, `ContainerAutoEnchantmentTable`,
//! `GuiComponentSlider`).

use super::autoenchantmenttable::{AUTO_INPUT, AUTO_OUTPUT, AUTO_XP};
use super::enchant_level::{clamp_target_level, LEAST, MOST};
use super::tabs::{Tab, BLUE, GREEN, LIGHT_BLUE};
use crate::redstone::bigbutton_screen::Piece;

pub const SIZE: [f32; 2] = [176.0, 175.0];
/// Input, output.
pub const SLOTS: [[f32; 2]; 2] = [[18.0, 40.0], [100.0, 40.0]];
pub const INVENTORY: [f32; 2] = [8.0, 93.0];
pub const GAUGE: [f32; 2] = [140.0, 30.0];
/// The line with the greatest level.
pub const GREATEST: [f32; 2] = [40.0, 25.0];
pub const SLIDER: [f32; 4] = [44.0, 39.0, 45.0, 12.0];

const PICKAXE: &str = "minecraft:diamond_pickaxe";

/// In the order they stand.
pub const TABS: [Tab; 3] = [
    Tab::new(BLUE, PICKAXE, "openblocks.gui.autoextract").with_flag(AUTO_INPUT),
    Tab::new(GREEN, "minecraft:bucket", "openblocks.gui.autodrink").with_flag(AUTO_XP),
    Tab::new(LIGHT_BLUE, PICKAXE, "openblocks.gui.autoeject")
        .with_flag(AUTO_OUTPUT)
        .shining(),
];
/// The name each tab's sides are saved under.
pub const SETS: [&str; 3] = ["inputSides", "xpSides", "outputSides"];

/// How far the handle moves for a level.
fn step() -> f64 {
    f64::from(SLIDER[2] - 10.0) / f64::from(MOST - LEAST + 1)
}

/// Where the handle stands at `level`.
fn handle(level: i32) -> f32 {
    let off = step() * f64::from(level - LEAST + 1);
    (f64::from(SLIDER[0]) + 1.0 + off).floor() as f32
}

/// The slider's bar and its handle, on the library's sheet and on the screen.
pub fn slider(level: i32) -> [Piece; 4] {
    let [x, y, w, h] = SLIDER;
    let bar = |u: f32, x: f32, w: f32| Piece {
        from: [u, 70.0, 1.0, h],
        to: [x, y, w, h],
    };
    [
        bar(0.0, x, 1.0),
        bar(1.0, x + 1.0, w - 2.0),
        bar(2.0, x + w - 1.0, 1.0),
        Piece {
            from: [3.0, 70.0, 9.0, 10.0],
            to: [handle(level), y + 1.0, 9.0, 10.0],
        },
    ]
}

/// Where the number stands that is `width` wide.
pub fn number_at(level: i32, width: f32) -> [f32; 2] {
    let half = (width / 2.0).floor();
    [handle(level) + 4.0 - half, SLIDER[1] + 15.0]
}

/// The level the mouse at `at` pulls the handle to; None beside the slider.
fn level_at(at: [f32; 2]) -> Option<i32> {
    let [x, y, w, h] = SLIDER;
    let [across, down] = [at[0].floor() - x, at[1].floor() - y];
    let on_it = (0.0..w).contains(&across) && (0.0..h).contains(&down);
    let off = f64::from(across) - 4.0;
    (on_it && off >= 0.0).then(|| clamp_target_level(LEAST + (off / step()).floor() as i32))
}

/// The slider of an open screen: it shows the level it was pulled to until the table has another.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slider {
    saved: i32,
    pulled: Option<i32>,
    unsent: bool,
}

impl Slider {
    /// The table's level, as this client knows it.
    pub fn follow(&mut self, saved: i32) {
        if self.saved != saved {
            self.saved = saved;
            // One that is still to be sent is newer.
            if !self.unsent {
                self.pulled = None;
            }
        }
    }

    pub fn shown(&self) -> i32 {
        self.pulled.unwrap_or(self.saved)
    }

    /// The mouse moved to `at` with the left button down.
    pub fn drag(&mut self, at: [f32; 2]) {
        if let Some(level) = level_at(at).filter(|level| *level != self.shown()) {
            self.pulled = Some(level);
            self.unsent = true;
        }
    }

    /// The level to tell the table, once.
    pub fn send(&mut self) -> Option<i32> {
        std::mem::take(&mut self.unsent)
            .then_some(self.pulled)
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(across: f32) -> [f32; 2] {
        [SLIDER[0] + across, SLIDER[1] + 5.0]
    }

    #[test]
    fn the_handle_goes_from_end_to_end() {
        assert_eq!([1, 2, 15, 30].map(handle), [46.0, 47.0, 62.0, 80.0]);
        let [x, _, w, _] = SLIDER;
        assert_eq!(handle(30) + 9.0, x + w);
        assert_eq!(number_at(1, 6.0), [47.0, 54.0]);
        assert_eq!(number_at(30, 11.0), [79.0, 54.0]);
    }

    #[test]
    fn every_level_can_be_pulled_to() {
        let levels: Vec<_> = (0..45).filter_map(|v| level_at(at(v as f32))).collect();
        assert_eq!((levels[0], levels[levels.len() - 1]), (1, 30));
        assert!((1..=30).all(|level| levels.contains(&level)));
        assert_eq!(level_at(at(3.0)), None);
        assert_eq!(level_at(at(45.0)), None);
        assert_eq!(level_at([60.0, 38.0]), None);
        assert_eq!(level_at([60.0, 51.0]), None);
    }

    #[test]
    fn a_level_is_sent_once_and_shown_until_the_table_has_another() {
        let mut slider = Slider::default();
        slider.follow(1);
        assert_eq!((slider.shown(), slider.send()), (1, None));
        slider.drag(at(44.0));
        assert_eq!((slider.shown(), slider.send()), (30, Some(30)));
        slider.follow(1);
        assert_eq!((slider.shown(), slider.send()), (30, None));
        slider.drag(at(44.0));
        assert_eq!(slider.send(), None);
        slider.follow(30);
        slider.follow(12);
        assert_eq!(slider.shown(), 12);
    }

    #[test]
    fn a_pull_that_is_not_sent_yet_outlives_the_tables_answer_to_the_last_one() {
        let mut slider = Slider::default();
        slider.follow(1);
        slider.drag(at(44.0));
        slider.follow(20);
        assert_eq!((slider.shown(), slider.send()), (30, Some(30)));
    }
}
