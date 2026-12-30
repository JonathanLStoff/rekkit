//! The box that slides in at the top left when a research is finished (`GuiResearchPopup`): the queue, its clock
//! and the layout. One popup shows at a time; the others wait for it to leave.

use crate::research::entry::Entry;
use std::collections::VecDeque;

/// How long one popup shows, in milliseconds.
pub const SHOWN_MS: u64 = 3000;
/// Width and height of the box.
pub const SIZE: [f32; 2] = [160.0, 32.0];
/// How far above its resting place the box starts.
const SLIDE: f64 = 36.0;

pub const TITLE: &str = "Research Completed!";
pub const TITLE_AT: [f32; 2] = [30.0, 7.0];
pub const TITLE_COLOR: u32 = 0xFFFF_FF00;
pub const NAME_COLOR: u32 = 0xFFFF_FFFF;
/// A wider name is shrunk to this width.
pub const NAME_WIDTH: f32 = 125.0;
pub const ICON_AT: [f32; 2] = [8.0, 8.0];
pub const ICON_SIZE: f32 = 16.0;

/// The finished researches still to be shown, and where the map opens next.
#[derive(Debug, Default)]
pub struct Popups {
    waiting: VecDeque<&'static Entry>,
    /// When the first one began to show, on the caller's clock.
    since_ms: u64,
    last_learnt: Option<[i32; 2]>,
}

impl Popups {
    pub const fn new() -> Self {
        Self {
            waiting: VecDeque::new(),
            since_ms: 0,
            last_learnt: None,
        }
    }

    /// A research was finished.
    pub fn queue(&mut self, entry: &'static Entry, now_ms: u64) {
        if self.waiting.is_empty() {
            self.since_ms = now_ms;
        }
        self.waiting.push_back(entry);
        self.last_learnt = Some([entry.column, entry.row]);
    }

    /// The popup to draw now and the y of its box. When one's time is over, this frame shows none and the next
    /// one's time starts.
    pub fn frame(&mut self, now_ms: u64) -> Option<(&'static Entry, i32)> {
        let entry = *self.waiting.front()?;
        let elapsed = now_ms.saturating_sub(self.since_ms);
        if elapsed > SHOWN_MS {
            self.waiting.pop_front();
            self.since_ms = now_ms;
            return None;
        }
        Some((entry, box_y(elapsed)))
    }

    /// Column and row of the research finished last, once: the map opens there, and after that where it was closed.
    pub fn take_last_learnt(&mut self) -> Option<[i32; 2]> {
        self.last_learnt.take()
    }
}

/// The y of the box this long after it began to show: 0 at rest, -36 out of sight.
fn box_y(elapsed_ms: u64) -> i32 {
    let time = elapsed_ms as f64 / SHOWN_MS as f64 * 2.0;
    // Up to 1 at half time and back down.
    let shown = if time > 1.0 { 2.0 - time } else { time };
    let away = (1.0 - shown * 4.0).max(0.0).powi(4);
    -((away * SLIDE) as i32)
}

/// Where a name this wide goes, relative to the box, and its scale.
pub fn name_place(width: f32) -> ([f32; 2], f32) {
    if width <= NAME_WIDTH {
        return ([30.0, 18.0], 1.0);
    }
    let scale = NAME_WIDTH / width;
    ([30.0, 16.0 + 2.0 / scale], scale)
}

/// The part of `ss_research.png` with the icon of this index: `[x, y, width, height]`.
pub fn icon_part(index: u8) -> [f32; 4] {
    let (column, row) = (index % 16, index / 16);
    [
        f32::from(column) * ICON_SIZE,
        f32::from(row) * ICON_SIZE,
        ICON_SIZE,
        ICON_SIZE,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::entry::Icon;

    static FIRST: Entry = Entry::new("FIRST", &[], 3, -2, Icon::Index(0));
    static SECOND: Entry = Entry::new("SECOND", &[], 7, 3, Icon::Index(1));

    fn shown(popups: &mut Popups, now: u64) -> Option<&'static str> {
        popups.frame(now).map(|(entry, _)| entry.key)
    }

    #[test]
    fn the_box_slides_in_rests_and_slides_out() {
        assert_eq!(box_y(0), -36);
        // Half of the way in: 36 * 0.5^4 is just over 2.
        assert_eq!(box_y(187), -2);
        for rest in [375, 1500, 2625] {
            assert_eq!(box_y(rest), 0);
        }
        assert_eq!(box_y(SHOWN_MS), -36);
        for ms in 0..SHOWN_MS / 2 {
            assert!(box_y(ms) <= box_y(ms + 1), "{ms}");
        }
    }

    #[test]
    fn a_popup_shows_for_three_seconds() {
        let mut popups = Popups::new();
        assert_eq!(popups.frame(5), None);
        popups.queue(&FIRST, 10_000);
        assert_eq!(popups.frame(10_000), Some((&FIRST, -36)));
        assert_eq!(popups.frame(11_500), Some((&FIRST, 0)));
        assert_eq!(shown(&mut popups, 13_000), Some("FIRST"));
        assert_eq!(shown(&mut popups, 13_001), None);
        assert_eq!(shown(&mut popups, 13_002), None);
    }

    #[test]
    fn several_show_one_after_the_other_each_for_its_full_time() {
        let mut popups = Popups::new();
        popups.queue(&FIRST, 1000);
        popups.queue(&SECOND, 2000);
        assert_eq!(shown(&mut popups, 4000), Some("FIRST"));
        assert_eq!(shown(&mut popups, 4100), None);
        assert_eq!(popups.frame(4100), Some((&SECOND, -36)));
        assert_eq!(shown(&mut popups, 7100), Some("SECOND"));
        assert_eq!(shown(&mut popups, 7101), None);
        // The clock starts anew after a pause.
        popups.queue(&FIRST, 90_000);
        assert_eq!(popups.frame(90_000), Some((&FIRST, -36)));
    }

    #[test]
    fn the_map_opens_once_at_the_last_one() {
        let mut popups = Popups::new();
        assert_eq!(popups.take_last_learnt(), None);
        popups.queue(&FIRST, 0);
        popups.queue(&SECOND, 0);
        assert_eq!(popups.take_last_learnt(), Some([7, 3]));
        assert_eq!(popups.take_last_learnt(), None);
    }

    #[test]
    fn a_long_name_shrinks_to_125_pixels() {
        assert_eq!(name_place(40.0), ([30.0, 18.0], 1.0));
        assert_eq!(name_place(125.0), ([30.0, 18.0], 1.0));
        assert_eq!(name_place(250.0), ([30.0, 20.0], 0.5));
    }

    #[test]
    fn icons_lie_in_rows_of_sixteen() {
        assert_eq!(icon_part(0), [0.0, 0.0, 16.0, 16.0]);
        assert_eq!(icon_part(18), [32.0, 16.0, 16.0, 16.0]);
    }
}
