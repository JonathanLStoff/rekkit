//! The cursor (`ItemCursor`): how far the stored block may be and what a click on it costs.

/// The blocks from which on a click costs experience.
const FREE: f64 = 10.0;

/// The original's number for a side of a block, from the way it faces.
pub fn side_of(face: [i32; 3]) -> Option<u8> {
    Some(match face {
        [0, -1, 0] => 0,
        [0, 1, 0] => 1,
        [0, 0, -1] => 2,
        [0, 0, 1] => 3,
        [-1, 0, 0] => 4,
        [1, 0, 0] => 5,
        _ => return None,
    })
}

/// From a player's feet to the corner of the block, as the original measures.
pub fn distance(feet: [f64; 3], block: [i32; 3]) -> f64 {
    let square = |(at, corner): (f64, i32)| (at - f64::from(corner)).powi(2);
    feet.into_iter().zip(block).map(square).sum::<f64>().sqrt()
}

pub fn in_reach(distance: f64, limit: i32) -> bool {
    distance < f64::from(limit)
}

/// The experience points a click takes in survival.
pub fn cost(distance: f64) -> i32 {
    (distance - FREE).max(0.0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_are_numbered_as_in_the_original() {
        let sides = [
            [0, -1, 0],
            [0, 1, 0],
            [0, 0, -1],
            [0, 0, 1],
            [-1, 0, 0],
            [1, 0, 0],
        ];
        assert_eq!(sides.map(side_of), [0, 1, 2, 3, 4, 5].map(Some));
        assert_eq!(side_of([1, 1, 0]), None);
    }

    #[test]
    fn measured_to_the_blocks_corner() {
        assert_eq!(distance([3.0, 0.0, 4.0], [0, 0, 0]), 5.0);
        assert_eq!(distance([-1.0, 7.0, -1.0], [-1, 5, -1]), 2.0);
    }

    #[test]
    fn the_limit_itself_is_too_far() {
        assert!(in_reach(63.99, 64));
        assert!(!in_reach(64.0, 64));
        assert!(!in_reach(0.0, 0));
    }

    #[test]
    fn ten_blocks_are_free() {
        assert_eq!([0.0, 10.0, 10.9, 11.0, 30.5].map(cost), [0, 0, 0, 1, 20]);
    }
}
