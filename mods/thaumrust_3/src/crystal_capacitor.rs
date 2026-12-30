//! The crystal capacitor (`TileCrystalCapacitor`): vis taken from nodes above their base level and given to
//! nodes below it.

pub const BLOCK: &str = "thaumrust_3:crystal_capacitor";
/// The most vis it takes in.
pub const CAPACITY: i16 = 100;
/// Ticks between two looks at the nodes in range. The original waits 5 seconds of real time.
pub const PERIOD: i32 = 100;
/// The saved vis of a placed capacitor.
pub const STORED: &str = "storedVis";
/// The entry of an item's custom data with its vis; an empty capacitor has none.
pub const AMOUNT: &str = "amount";

/// Moves 1 vis between the store and the first node that has too much or too little, and returns that node
/// with the change to its level. `nodes` are key, level and base level of those in range, in their order.
pub fn exchange(
    stored: &mut i16,
    nodes: impl IntoIterator<Item = (u32, i32, i32)>,
) -> Option<(u32, i32)> {
    for (key, level, base) in nodes {
        if level > base && *stored < CAPACITY {
            *stored += 1;
            return Some((key, -1));
        }
        if level < base && *stored > 0 {
            *stored -= 1;
            return Some((key, 1));
        }
    }
    None
}

/// Whether the wait is over at game time `now`. `due` is the end of the wait, None since the chunk loaded:
/// the original does not save it. Both are the low bits of the game time and may wrap.
pub fn is_due(now: i32, due: Option<i32>) -> bool {
    // A wait longer than the period means that the clock was set back.
    due.is_none_or(|due| !(1..=PERIOD).contains(&due.wrapping_sub(now)))
}

/// The green part of the crystals' colour, whose red and blue are 1: white when empty, magenta when full.
/// The original draws each part times 255 / 220, at most 1.
pub fn green(stored: i16) -> f32 {
    1.0 - f32::from(stored) / f32::from(CAPACITY) * 0.8
}

/// The item's tooltip; None when it is empty.
pub fn tooltip(amount: i16) -> Option<String> {
    (amount > 0).then(|| format!("Holds {amount} vis"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_from_a_node_above_its_base_until_full() {
        let mut stored = 98;
        let node = [(7, 210, 200)];
        assert_eq!(exchange(&mut stored, node), Some((7, -1)));
        assert_eq!(exchange(&mut stored, node), Some((7, -1)));
        assert_eq!(stored, CAPACITY);
        assert_eq!(exchange(&mut stored, node), None);
        assert_eq!(stored, CAPACITY);
    }

    #[test]
    fn gives_to_a_node_below_its_base_until_empty() {
        let mut stored = 1;
        let node = [(7, 20, 40)];
        assert_eq!(exchange(&mut stored, node), Some((7, 1)));
        assert_eq!(exchange(&mut stored, node), None);
        assert_eq!(stored, 0);
    }

    #[test]
    fn leaves_a_node_at_its_base_alone() {
        let mut stored = 50;
        assert_eq!(exchange(&mut stored, [(7, 40, 40)]), None);
        assert_eq!(exchange(&mut stored, []), None);
        assert_eq!(stored, 50);
    }

    #[test]
    fn serves_only_the_first_node_it_can() {
        let nodes = [(1, 40, 40), (2, 37, 40), (3, 43, 40)];
        // Empty, it has nothing for the low node and goes on to the next.
        let mut stored = 0;
        assert_eq!(exchange(&mut stored, nodes), Some((3, -1)));
        assert_eq!(exchange(&mut stored, nodes), Some((2, 1)));
        // Full, it passes over the high one.
        let mut stored = CAPACITY;
        assert_eq!(
            exchange(&mut stored, [(3, 43, 40), (2, 37, 40)]),
            Some((2, 1))
        );
    }

    #[test]
    fn waits_a_period_and_not_after_a_reload() {
        assert!(is_due(0, None));
        assert!(!is_due(1000, Some(1100)));
        assert!(!is_due(1099, Some(1100)));
        assert!(is_due(1100, Some(1100)));
        assert!(is_due(1500, Some(1100)));
        // The clock wraps or is set back.
        let due = i32::MAX.wrapping_add(PERIOD);
        assert!(!is_due(i32::MAX, Some(due)));
        assert!(is_due(due, Some(due)));
        assert!(is_due(5, Some(1100)));
    }

    #[test]
    fn turns_from_white_to_magenta() {
        assert!((green(0) - 1.0).abs() < 1e-6);
        assert!((green(50) - 0.6).abs() < 1e-6);
        assert!((green(CAPACITY) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn the_tooltip_names_the_vis_unless_empty() {
        assert_eq!(tooltip(37).as_deref(), Some("Holds 37 vis"));
        assert_eq!(tooltip(0), None);
    }
}
