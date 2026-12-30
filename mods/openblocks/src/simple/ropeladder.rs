//! The rope ladder (`BlockRopeLadder`): where it goes, how far its column hangs, whom it stops.
//!
//! Its `facing` is the side it was placed on, which looks away from the block behind it. The rope
//! hangs on the plane of that block.

/// How thick the rope is for what walks into it, in blocks.
const THICKNESS: f64 = 1.0 / 16.0;

/// The facing of a rope ladder placed on `face` of a block; the top and the bottom take none.
pub fn placed(face: &str) -> Option<&'static str> {
    opposite(face).and_then(opposite)
}

pub fn opposite(side: &str) -> Option<&'static str> {
    Some(match side {
        "north" => "south",
        "south" => "north",
        "west" => "east",
        "east" => "west",
        _ => return None,
    })
}

/// The cells below a rope ladder just placed at height `y` that get one too, from a stack of
/// `count` with the placed one still in it, as long as the cells are free. They end one above the
/// lowest cell of the world.
pub fn column(y: i32, lowest: i32, count: u32, infinite: bool) -> impl Iterator<Item = i32> {
    let most = if infinite {
        usize::MAX
    } else {
        count.saturating_sub(1) as usize
    };
    (lowest.saturating_add(1)..y).rev().take(most)
}

/// Whether a rope ladder at height `y` goes with the one above it.
pub fn goes_along(y: i32, lowest: i32) -> bool {
    y > lowest
}

/// Whether a change beside it takes a rope ladder down.
pub fn falls(air_behind: bool, rope_above: bool) -> bool {
    air_behind && !rope_above
}

/// How many items one gives when it is broken.
pub fn drops(infinite: bool) -> i32 {
    i32::from(!infinite)
}

/// Whether the rope stops someone who looks along `yaw`: only who looks at the block behind it.
pub fn stops(facing: &str, yaw: f32) -> bool {
    let quarter = (f64::from(yaw) / 90.0 + 0.5).floor().rem_euclid(4.0);
    let looks = ["south", "west", "north", "east"][quarter as usize % 4];
    opposite(facing) == Some(looks)
}

/// What of the rope in the cell `at` stops anyone, lowest corner first.
pub fn slab(facing: &str, at: [i32; 3]) -> [f64; 6] {
    let [x, y, z] = at.map(f64::from);
    let mut slab = [x, y, z, x + 1.0, y + 1.0, z + 1.0];
    match facing {
        "south" => slab[5] = z + THICKNESS,
        "north" => slab[2] = z + 1.0 - THICKNESS,
        "east" => slab[3] = x + THICKNESS,
        _ => slab[0] = x + 1.0 - THICKNESS,
    }
    slab
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_away_from_the_block_it_is_placed_on() {
        for side in ["north", "south", "west", "east"] {
            assert_eq!(placed(side), Some(side));
        }
        assert_eq!(placed("up"), None);
        assert_eq!(placed("down"), None);
    }

    #[test]
    fn a_column_takes_the_whole_stack_and_ends_above_the_lowest_cell() {
        let cells = |y, count, infinite| column(y, -64, count, infinite).collect::<Vec<_>>();
        assert_eq!(cells(5, 3, false), [4, 3]);
        assert_eq!(cells(5, 1, false), [0; 0]);
        assert_eq!(cells(5, 0, false), [0; 0]);
        assert_eq!(cells(-61, 64, false), [-62, -63]);
        assert_eq!(cells(-61, 1, true), [-62, -63]);
        assert_eq!(cells(-64, 64, false), [0; 0]);
        assert!(goes_along(-63, -64));
        assert!(!goes_along(-64, -64));
    }

    #[test]
    fn falls_with_the_block_behind_it_unless_it_hangs_from_a_rope() {
        assert!(falls(true, false));
        assert!(!falls(true, true));
        assert!(!falls(false, false));
    }

    #[test]
    fn a_rope_of_the_infinite_mode_gives_nothing() {
        assert_eq!(drops(false), 1);
        assert_eq!(drops(true), 0);
    }

    #[test]
    fn stops_only_who_looks_at_the_block_behind() {
        assert!(stops("south", 180.0));
        assert!(stops("south", -180.0));
        assert!(stops("south", 540.0));
        assert!(stops("south", 136.0));
        assert!(!stops("south", 134.0));
        assert!(!stops("south", 0.0));
        assert!(stops("north", 0.0));
        assert!(stops("east", 90.0));
        assert!(stops("west", -90.0));
        assert!(!stops("west", f32::NAN));
    }

    #[test]
    fn the_slab_stands_at_the_block_behind() {
        let at = [2, 3, 4];
        assert_eq!(slab("south", at), [2.0, 3.0, 4.0, 3.0, 4.0, 4.0625]);
        assert_eq!(slab("north", at), [2.0, 3.0, 4.9375, 3.0, 4.0, 5.0]);
        assert_eq!(slab("east", at), [2.0, 3.0, 4.0, 2.0625, 4.0, 5.0]);
        assert_eq!(slab("west", at), [2.9375, 3.0, 4.0, 3.0, 4.0, 5.0]);
    }
}
