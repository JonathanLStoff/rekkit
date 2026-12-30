//! The vacuum hopper's model (`ModelVacuumHopper`): a body, and a valve on each side something
//! goes out through. Boxes count in pixels from the block's middle, y down.

use super::sides::{has, Direction, SideConfig};

/// A box: its low corner, its size and where it is on the texture.
pub type Part = ([f32; 3], [f32; 3], [f32; 2]);

pub const BODY: Part = ([-4.0; 3], [8.0; 3], [0.0, 0.0]);
const PLATE: Part = ([-2.5, -5.0, -2.5], [5.0, 1.0, 5.0], [0.0, 22.0]);

/// The boxes of the valve on `side`, standing up; `lay` puts them there.
pub fn valve(items: &SideConfig, xp: &SideConfig, side: Direction) -> Option<[Part; 2]> {
    let left = match (has(items, side), has(xp, side)) {
        (true, true) => 0.0,
        (false, true) => 12.0,
        (true, false) => 24.0,
        (false, false) => return None,
    };
    Some([PLATE, ([-1.5, -8.0, -1.5], [3.0; 3], [left, 16.0])])
}

/// A point of a standing part, in blocks from the middle and y down, laid to `side`: where it is
/// in the block.
pub fn lay(side: Direction, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = match side {
        Direction::Up => [x, y, z],
        Direction::Down => [x, -y, -z],
        Direction::East => [-y, x, z],
        Direction::West => [y, -x, z],
        Direction::North => [x, z, -y],
        Direction::South => [x, -z, y],
    };
    // The renderer turns the whole model over.
    [0.5 + x, 0.5 - y, 0.5 - z]
}

#[cfg(test)]
mod tests {
    use super::super::sides::from_bits;
    use super::*;

    #[test]
    fn a_valve_ends_at_the_side_it_is_for() {
        let end = [0.0, -0.5, 0.0];
        for side in Direction::ALL {
            let way = side.offset().map(|v| 0.5 + v as f32 * 0.5);
            assert_eq!(lay(side, end), way, "{side:?}");
        }
    }

    #[test]
    fn the_cap_shows_what_goes_out() {
        let (items, xp) = (from_bits(0b11), from_bits(0b101));
        let cap = |side| valve(&items, &xp, side).map(|[_, (_, _, offset)]| offset);
        assert_eq!(cap(Direction::Down), Some([0.0, 16.0]));
        assert_eq!(cap(Direction::Up), Some([24.0, 16.0]));
        assert_eq!(cap(Direction::North), Some([12.0, 16.0]));
        assert_eq!(cap(Direction::South), None);
    }
}
