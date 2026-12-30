//! Who may use a luggage's inventory (`GenericInventory.isUseableByPlayer` in `EntityLuggage`).

/// Below this squared distance from its feet to the player's.
const REACH_SQUARED: f64 = 64.0;

pub fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

pub fn usable(luggage: [f64; 3], player: [f64; 3]) -> bool {
    distance_squared(luggage, player) < REACH_SQUARED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_blocks_are_too_far() {
        assert!(usable([0.0; 3], [7.9, 0.0, 0.0]));
        assert!(!usable([0.0; 3], [0.0, 0.0, 8.0]));
    }
}
