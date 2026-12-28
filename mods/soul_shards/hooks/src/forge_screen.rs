//! The soul forge's screen: vanilla's furnace panel with the original's flame and arrow.
//!
//! `forge`'s block entity part answers the engine's `screen` and `screen_draw_v2` from here.

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};

use crate::forge::{DATA_FUEL, DATA_FUEL_TOTAL, DATA_PROGRESS, DATA_TIME};

const SIZE: [f32; 2] = [176.0, 166.0];
/// The input, the fuel and the output.
const PLACES: [[f32; 2]; 3] = [[56.0, 17.0], [56.0, 53.0], [116.0, 35.0]];

const PANEL: &str = "minecraft:textures/gui/container/furnace.png";
// The game keeps the flame and the arrow in sprites of their own, no longer beside the panel.
const FLAME: &str = "minecraft:container/furnace/lit_progress";
const ARROW: &str = "minecraft:container/furnace/burn_progress";

/// Nothing to attach: the block entity has one part, `forge`'s.
pub fn register(_: &mut dyn Registrar) {}

/// The screen's size and where its slots are.
pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: PLACES.map(Some).to_vec(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

/// `part` of `whole` on a gauge `length` long, rounded down.
fn scaled(part: i32, whole: i32, length: i32) -> i32 {
    let filled = i64::from(part) * i64::from(length) / i64::from(whole.max(1));
    filled.clamp(0, i64::from(length)) as i32
}

/// How high the flame is, of its 14 pixels; `None` without fuel.
fn flame(data: &[i32]) -> Option<i32> {
    let at = |slot: usize| data.get(slot).copied().unwrap_or(0);
    let fuel = at(DATA_FUEL);
    (fuel > 0).then(|| scaled(fuel, at(DATA_FUEL_TOTAL), 12) + 2)
}

/// How long the arrow is, of its 24 pixels; `None` without fuel or progress.
fn arrow(data: &[i32]) -> Option<i32> {
    let at = |slot: usize| data.get(slot).copied().unwrap_or(0);
    let (progress, time) = (at(DATA_PROGRESS), at(DATA_TIME));
    let shown = at(DATA_FUEL) > 0 && progress > 0 && time > 0;
    shown.then(|| (scaled(progress, time, 24) + 1).min(24))
}

/// Draws the screen from the menu's data slots.
pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let (flame, arrow) = (flame(event.data), arrow(event.data));
    let mut page = Page::new(event.draw, event.origin, PANEL, SIZE);
    if let Some(height) = flame {
        // It burns down: its foot stays, and its top is cut off.
        let (height, cut) = (height as f32, (14 - height) as f32);
        page.sprite(FLAME, [0.0, cut, 14.0, height], [56.0, 36.0 + cut], None);
    }
    if let Some(width) = arrow {
        page.sprite(ARROW, [0.0, 0.0, width as f32, 16.0], [79.0, 34.0], None);
    }
    page.text("Soul Forge", [60.0, 6.0], LABEL);
    page.text("Inventory", [8.0, SIZE[1] - 94.0], LABEL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flame_shrinks_with_the_fuel_and_goes_out() {
        let heights = [1600, 800, 1, 0].map(|fuel| flame(&[fuel, 1600, 0, 0]));
        assert_eq!(heights, [Some(14), Some(8), Some(2), None]);
    }

    #[test]
    fn the_arrow_grows_with_the_progress() {
        let widths = [0, 1, 100, 199, 200].map(|progress| arrow(&[800, 1600, progress, 200]));
        assert_eq!(widths, [None, Some(1), Some(13), Some(24), Some(24)]);
    }

    #[test]
    fn the_arrow_shows_only_while_fuel_is_left() {
        assert_eq!(arrow(&[0, 1600, 100, 200]), None);
        assert_eq!(arrow(&[800, 1600, 100, 0]), None);
    }

    #[test]
    fn nothing_burns_before_the_first_values_arrive() {
        assert_eq!((flame(&[]), arrow(&[])), (None, None));
    }
}
