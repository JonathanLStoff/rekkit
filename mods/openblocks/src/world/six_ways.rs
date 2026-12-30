//! The blocks that look to any of the six sides (`BlockRotationMode.SIX_DIRECTIONS`).

pub use rekkit_core::side::Direction;

use crate::base::facing;

/// The side towards a player who looks along `yaw` and `pitch` (`BlockUtils.get3dOrientation`,
/// turned round).
pub fn towards_player(yaw: f32, pitch: f32) -> &'static str {
    if pitch > 45.5 {
        "up"
    } else if pitch < -45.5 {
        "down"
    } else {
        facing::towards_player(yaw)
    }
}

/// The side a block state names.
pub fn named(name: &str) -> Option<Direction> {
    Some(match name {
        "down" => Direction::Down,
        "up" => Direction::Up,
        "north" => Direction::North,
        "south" => Direction::South,
        "west" => Direction::West,
        "east" => Direction::East,
        _ => return None,
    })
}

/// The cell `steps` away from `pos`.
pub fn beside(pos: [i32; 3], side: Direction, steps: i32) -> [i32; 3] {
    let step = side.offset();
    std::array::from_fn(|i| pos[i] + step[i] * steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_at_who_places_it() {
        assert_eq!(towards_player(0.0, 0.0), "north");
        assert_eq!(towards_player(90.0, -45.5), "east");
        assert_eq!(towards_player(0.0, 45.5), "north");
        assert_eq!(towards_player(0.0, 45.6), "up");
        assert_eq!(towards_player(0.0, -90.0), "down");
    }

    #[test]
    fn every_side_has_its_name() {
        for side in Direction::ALL {
            let name = format!("{side:?}").to_lowercase();
            assert_eq!(named(&name), Some(side));
        }
        assert_eq!(named("inside"), None);
    }

    #[test]
    fn steps_go_to_the_side() {
        assert_eq!(beside([1, 2, 3], Direction::Down, 1), [1, 1, 3]);
        assert_eq!(beside([1, 2, 3], Direction::West, 2), [-1, 2, 3]);
    }
}
