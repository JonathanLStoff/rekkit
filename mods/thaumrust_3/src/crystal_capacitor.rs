pub const BLOCK: &str = "thaumrust_3:crystal_capacitor";

pub const CAPACITY: i16 = 100;

pub const PERIOD: i32 = 100;

pub const STORED: &str = "storedVis";

pub const AMOUNT: &str = "amount";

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

pub fn is_due(now: i32, due: Option<i32>) -> bool {
    due.is_none_or(|due| !(1..=PERIOD).contains(&due.wrapping_sub(now)))
}

pub fn green(stored: i16) -> f32 {
    1.0 - f32::from(stored) / f32::from(CAPACITY) * 0.8
}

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

        let mut stored = 0;
        assert_eq!(exchange(&mut stored, nodes), Some((3, -1)));
        assert_eq!(exchange(&mut stored, nodes), Some((2, 1)));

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
