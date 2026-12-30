//! The Axe of the Stream: which log it takes instead of the one struck, and what that wears
//! (`ItemElementalAxe`).

use crate::magical_trees::{GREATWOOD_LOG, SILVERWOOD_LOG};
use std::collections::HashSet;

pub const AXE: &str = "thaumrust_3:axe_of_the_stream";

/// The block tag of everything the axe takes for a log.
pub const LOGS: &str = "minecraft:logs";

pub const SOUND: &str = "thaumrust_3:bubble";
pub const SOUND_VOLUME: f32 = 0.15;

/// The colour of the bubbles at both ends.
pub const BUBBLES: [f32; 3] = [0.33, 0.33, 1.0];

/// The trail of the drops on their way to the player: bubbles.
pub const TRAIL: i16 = 10;

/// The wear of a log taken by breaking.
pub const BREAK_WEAR: i32 = 1;

/// Once this many logs are known, no further ones are looked for.
const ENOUGH: usize = 1024;

/// What counts as one kind of log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogKind<'a> {
    /// The game's own overworld logs: in the original they were one block.
    Overworld,
    /// Greatwood and silverwood: one block in the original too.
    Magical,
    /// Every other log goes only with itself.
    Own(&'a str),
}

impl<'a> LogKind<'a> {
    /// The kind of a block that is in [`LOGS`].
    pub fn of(id: &'a str) -> Self {
        if [GREATWOOD_LOG, SILVERWOOD_LOG].contains(&id) {
            return Self::Magical;
        }
        match id.strip_prefix("minecraft:") {
            Some(name) if !name.ends_with("_stem") && !name.ends_with("_hyphae") => Self::Overworld,
            _ => Self::Own(id),
        }
    }
}

/// The wear of a right click. It goes 2, 1, 2, 1, whoever clicks: `second` is every other click.
pub fn click_wear(second: bool) -> i32 {
    if second { 1 } else { 2 }
}

/// The log farthest from `start` of those that hang together with it, corners included; `start` itself if it is
/// alone. `same` tells whether a place holds a log of the kind of `start`. Of two equally far, the first found.
pub fn farthest(start: [i32; 3], mut same: impl FnMut([i32; 3]) -> bool) -> [i32; 3] {
    let mut logs = vec![start];
    let mut asked = HashSet::from([start]);
    let mut next = 0;
    while next < logs.len() && logs.len() < ENOUGH {
        let [x, y, z] = logs[next];
        next += 1;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let place = [x + dx, y + dy, z + dz];
                    if asked.insert(place) && same(place) {
                        logs.push(place);
                    }
                }
            }
        }
    }
    let mut best = (0, start);
    for log in logs {
        let distance = squared_distance(start, log);
        if distance > best.0 {
            best = (distance, log);
        }
    }
    best.1
}

fn squared_distance(a: [i32; 3], b: [i32; 3]) -> i64 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| (i64::from(a) - i64::from(b)).pow(2))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn among(logs: &[[i32; 3]]) -> [i32; 3] {
        farthest(logs[0], |place| logs.contains(&place))
    }

    #[test]
    fn the_far_end_goes_first_and_a_lone_log_goes_itself() {
        let trunk = [[0, 0, 0], [0, 1, 0], [0, 2, 0], [1, 3, 1]];
        assert_eq!(among(&trunk), [1, 3, 1]);
        assert_eq!(among(&[[5, 64, -5]]), [5, 64, -5]);
    }

    #[test]
    fn logs_hang_together_by_corners_but_not_over_a_gap() {
        let logs = [[0, 0, 0], [1, 1, 1], [2, 2, 2], [-4, 0, 0]];
        assert_eq!(among(&logs), [2, 2, 2]);
    }

    #[test]
    fn of_two_equally_far_the_lower_x_goes_first() {
        assert_eq!(among(&[[0, 0, 0], [1, 0, 0], [-1, 0, 0]]), [-1, 0, 0]);
    }

    #[test]
    fn the_search_ends_after_1024_logs() {
        let line = |[x, y, z]: [i32; 3]| x >= 0 && y == 0 && z == 0;
        assert_eq!(farthest([0, 0, 0], line), [1023, 0, 0]);
        // Solid wood without an end: it stops, and stays near.
        let far = farthest([0, 0, 0], |_| true);
        assert!(far.iter().all(|c| c.abs() <= 6), "{far:?}");
    }

    #[test]
    fn overworld_logs_are_one_kind_and_the_magical_ones_another() {
        let kind = LogKind::of;
        let oak = kind("minecraft:oak_log");
        let great = kind(GREATWOOD_LOG);
        assert_eq!(oak, kind("minecraft:birch_log"));
        assert_eq!(oak, kind("minecraft:spruce_wood"));
        assert_ne!(oak, kind("minecraft:crimson_stem"));
        assert_ne!(oak, great);
        assert_eq!(great, kind(SILVERWOOD_LOG));
        assert_ne!(great, kind("minecraft:crimson_stem"));
        assert_ne!(great, kind("other:greatwood_log"));
    }

    #[test]
    fn two_clicks_in_turn_wear_three() {
        assert_eq!([false, true, false].map(click_wear), [2, 1, 2]);
    }
}
