//! Collecting what lies around (`EntityAICollectItem`).

use crate::luggage::container::distance_squared;

pub const SPEED: f64 = 0.4;
/// 1 around it, and 10 more.
const REACH: f64 = 11.0;
/// Below this distance it eats.
const MOUTH: f64 = 1.0;
/// Ticks that have to pass between two of its sounds.
const SILENCE: i32 = 15;

pub const EATS_FOOD: &str = "openblocks:luggage.eat.food";
pub const EATS_ITEM: &str = "openblocks:luggage.eat.item";

/// The corners of the box in which it looks.
pub fn field(at: [f64; 3]) -> [[f64; 3]; 2] {
    [at.map(|c| c - REACH), at.map(|c| c + REACH)]
}

/// The nearest of `items`, the first of several as near.
pub fn nearest<T>(from: [f64; 3], items: impl IntoIterator<Item = (T, [f64; 3])>) -> Option<T> {
    let mut best: Option<(T, f64)> = None;
    for (item, at) in items {
        let far = distance_squared(from, at);
        if best.as_ref().is_none_or(|(_, least)| far < *least) {
            best = Some((item, far));
        }
    }
    best.map(|(item, _)| item)
}

pub fn reaches(from: [f64; 3], item: [f64; 3]) -> bool {
    distance_squared(from, item) < MOUTH * MOUTH
}

/// Ticks it may take from the end of its path to the item. The game's path ends in the block
/// before; the original's went on to the item's own.
pub const LAST_STEPS: i32 = 40;

/// Whether the item is so close to the path's end that it walks straight on.
pub fn walks_on(from: [f64; 3], item: [f64; 3]) -> bool {
    distance_squared(from, item) <= 2.5 * 2.5
}

pub fn heard(ticks_since: i32) -> bool {
    ticks_since > SILENCE
}

pub fn pitch(roll: f32) -> f32 {
    1.0 + roll * 0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_walks_on_from_the_block_before() {
        // Where the game's path to an item 8 blocks away ended.
        let (end, item) = ([0.5, 0.0, 7.23], [0.5, 0.0, 8.5]);
        assert!(!reaches(end, item) && walks_on(end, item));
        assert!(!walks_on([0.5, 0.0, 5.0], item));
    }

    #[test]
    fn takes_the_nearest_and_the_first_of_two() {
        let items = [
            ("far", [5.0, 0.0, 0.0]),
            ("first", [0.0, 0.0, 2.0]),
            ("second", [2.0, 0.0, 0.0]),
        ];
        assert_eq!(nearest([0.0; 3], items), Some("first"));
        assert_eq!(nearest::<()>([0.0; 3], []), None);
    }

    #[test]
    fn looks_eleven_blocks_each_way() {
        assert_eq!(
            field([1.0, 2.0, 3.0]),
            [[-10.0, -9.0, -8.0], [12.0, 13.0, 14.0]]
        );
        assert!(reaches([0.0; 3], [0.0, 0.0, 0.9]) && !reaches([0.0; 3], [0.0, 1.0, 0.0]));
    }

    #[test]
    fn is_quiet_for_fifteen_ticks() {
        assert!(!heard(15) && heard(16));
    }
}
