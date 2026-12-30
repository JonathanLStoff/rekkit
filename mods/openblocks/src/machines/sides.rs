//! The sides a machine puts out through or takes in from (`SyncableSides`), and its automatic
//! flags (`SyncableFlags`). A set is a [`SideConfig`]: a chosen side is `Omni`, any other
//! `Disabled`; what a set is for stands in the name it is saved under. A new machine has none.

pub use rekkit_core::side::{Direction, SideConfig, SideMode};

pub fn has(set: &SideConfig, side: Direction) -> bool {
    set.mode(side) != SideMode::Disabled
}

/// A click on a side of the screen's cube.
pub fn toggle(set: &mut SideConfig, side: Direction) {
    let mode = if has(set, side) {
        SideMode::Disabled
    } else {
        SideMode::Omni
    };
    set.set_mode(side, mode);
}

/// As it is saved: a bit for each side, from the lowest: down, up, north, south, west, east.
pub fn bits(set: &SideConfig) -> u8 {
    let chosen = Direction::ALL.into_iter().filter(|side| has(set, *side));
    chosen.fold(0, |bits, side| bits | 1 << side as u8)
}

pub fn from_bits(bits: u8) -> SideConfig {
    let mut set = SideConfig::default();
    for side in Direction::ALL {
        if bits & 1 << side as u8 != 0 {
            set.set_mode(side, SideMode::Omni);
        }
    }
    set
}

/// The chosen sides in a chance order (`Collections.shuffle`): the first that will is the one.
/// `below(n)` draws a number from 0 up to n.
pub fn shuffled(set: &SideConfig, mut below: impl FnMut(u32) -> u32) -> Vec<Direction> {
    let mut sides: Vec<_> = Direction::ALL
        .into_iter()
        .filter(|side| has(set, *side))
        .collect();
    let mut left = sides.len();
    while left > 1 {
        let drawn = below(left as u32) as usize;
        left -= 1;
        sides.swap(left, drawn.min(left));
    }
    sides
}

pub fn flag(flags: u8, number: usize) -> bool {
    number < 8 && flags & 1 << number != 0
}

pub fn toggle_flag(flags: u8, number: usize) -> u8 {
    if number < 8 {
        flags ^ 1 << number
    } else {
        flags
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_set_has_no_side_and_a_click_changes_one() {
        let mut set = SideConfig::default();
        assert_eq!(bits(&set), 0);
        toggle(&mut set, Direction::East);
        assert_eq!(bits(&set), 32);
        toggle(&mut set, Direction::Down);
        assert_eq!(bits(&set), 33);
        toggle(&mut set, Direction::East);
        assert_eq!(bits(&set), 1);
        assert!(has(&set, Direction::Down) && !has(&set, Direction::Up));
    }

    #[test]
    fn a_saved_set_comes_back_and_other_bits_are_nothing() {
        for saved in 0..=u8::MAX {
            assert_eq!(bits(&from_bits(saved)), saved & 63);
        }
    }

    #[test]
    fn each_chosen_side_is_drawn_once_and_each_can_be_the_first() {
        let set = from_bits(0b10_1101);
        let mut first = Vec::new();
        for start in 0..4 {
            let sides = shuffled(&set, |n| start % n);
            let mut sorted = sides.clone();
            sorted.sort_by_key(|side| *side as u8);
            let chosen = [
                Direction::Down,
                Direction::North,
                Direction::South,
                Direction::East,
            ];
            assert_eq!(sorted, chosen);
            first.push(sides[0]);
        }
        first.sort_by_key(|side| *side as u8);
        first.dedup();
        assert!(first.len() > 1);
        assert!(shuffled(&SideConfig::default(), |_| 9).is_empty());
        assert_eq!(shuffled(&from_bits(2), |_| 9), [Direction::Up]);
    }

    #[test]
    fn flags_are_bits_in_the_order_of_the_tabs_names() {
        assert!(flag(4, 2) && !flag(4, 1) && !flag(255, 8));
        assert_eq!(toggle_flag(4, 1), 6);
        assert_eq!(toggle_flag(6, 2), 2);
        assert_eq!(toggle_flag(6, 9), 6);
    }
}
