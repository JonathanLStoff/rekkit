//! The block placer (`TileEntityBlockPlacer`): who uses its item, and on what.

use super::six_ways::{beside, Direction};

/// How far beyond the target the player stands who uses the item.
const AWAY: i32 = 2;
const EYES: f64 = 1.62;

/// The one use of an item on the cell before the placer (`UseItemAction`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Use {
    /// The cell clicked, the one the block goes to.
    pub target: [i32; 3],
    /// The click on it: its middle, on the side away from the placer.
    pub point: [f64; 3],
    pub face: [i32; 3],
    pub eye: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// The player looks back at the placer. The original's stands on the corner of its cell, which
/// changes nothing it does.
pub fn use_of(placer: [i32; 3], facing: Direction) -> Use {
    let target = beside(placer, facing, 1);
    let [x, y, z] = beside(target, facing, AWAY).map(f64::from);
    let (yaw, pitch) = match facing {
        Direction::Down => (0.0, -90.0),
        Direction::Up => (0.0, 90.0),
        Direction::North => (0.0, 0.0),
        Direction::South => (180.0, 0.0),
        Direction::West => (-90.0, 0.0),
        Direction::East => (90.0, 0.0),
    };
    Use {
        target,
        point: target.map(|at| f64::from(at) + 0.5),
        face: facing.offset(),
        eye: [x + 0.5, y + EYES, z + 0.5],
        yaw,
        pitch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_two_beyond_and_looks_back() {
        let down = use_of([0, 10, 0], Direction::Down);
        assert_eq!(down.target, [0, 9, 0]);
        assert_eq!(down.point, [0.5, 9.5, 0.5]);
        assert_eq!(down.face, [0, -1, 0]);
        assert_eq!(down.eye, [0.5, 7.0 + EYES, 0.5]);
        assert_eq!((down.yaw, down.pitch), (0.0, -90.0));
    }

    /// `UseItemAction#usePlayer`'s own sums, from the player's cell to the clicked one.
    #[test]
    fn looks_as_the_original_works_it_out() {
        for facing in Direction::ALL {
            let [x, y, z] = facing.offset().map(|step| f64::from(-AWAY * step));
            let yaw = (x.atan2(z) * -180.0 / std::f64::consts::PI) as f32;
            let pitch = (y.atan2(x.hypot(z)) * -180.0 / std::f64::consts::PI) as f32;
            let ours = use_of([0; 3], facing);
            assert_eq!(ours.yaw.rem_euclid(360.0), yaw.rem_euclid(360.0));
            assert_eq!(ours.pitch, pitch);
        }
    }

    /// 1.8 blocks tall, it must not stand where the block goes.
    #[test]
    fn stands_clear_of_the_target() {
        for facing in Direction::ALL {
            let used = use_of([0; 3], facing);
            let feet = used.eye[1] - EYES;
            let target = used.target.map(f64::from);
            let level = feet < target[1] + 1.0 && feet + 1.8 > target[1];
            let beside = (used.eye[0] - used.point[0]).abs() > 0.8
                || (used.eye[2] - used.point[2]).abs() > 0.8;
            assert!(!level || beside, "{facing:?}");
        }
    }
}
