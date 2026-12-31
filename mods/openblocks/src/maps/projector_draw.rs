//! What stands on the projector's slab (`ModelProjector`) and its cone of light
//! (`BlockProjectorRenderer`).

use std::f64::consts::TAU;

/// The size of the model's texture.
pub const TEXTURE: [f32; 2] = [32.0, 32.0];
/// Where the model's own corner is in the block, in blocks.
pub const PLACE: [f32; 3] = [0.25, 0.5, 0.25];
/// How high over the block's foot the map's height 0 lies.
pub const MAP: f32 = 1.0;
/// The slab's top, where the cone begins, and the cone's height.
const SLAB: f64 = 0.5;

/// How the model stands: the turns of its two plates and the lean of the arms, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub plate: f32,
    pub lamp: f32,
    pub lean: f32,
}

/// `renderProjector`: it moves while it has a map.
pub fn pose(active: bool, ticks: i64) -> Pose {
    if !active {
        return Pose::default();
    }
    let turn = |speed: f64| (ticks as f64 * speed).rem_euclid(TAU);
    Pose {
        plate: turn(0.01).to_degrees() as f32,
        lamp: turn(0.3).to_degrees() as f32,
        lean: (0.25 * turn(0.005).sin() + 0.25).to_degrees() as f32,
    }
}

/// A box of the model, in pixels, with its turns in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    /// About the upright through the model's middle.
    pub turn: f32,
    pub arm: Option<Arm>,
}

/// An arm's foot on its plate, how it is turned there about the upright, and then how it leans.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub foot: [f32; 3],
    pub turn: f32,
    pub lean: f32,
}

/// The upright the plates turn about.
pub const MIDDLE: [f32; 3] = [4.0, 0.0, 4.0];

pub fn parts(pose: Pose) -> [Part; 10] {
    let part = |at, size, offset, turn| Part {
        at,
        size,
        offset,
        turn,
        arm: None,
    };
    let arm = |index: u8, x: f32, z: f32, turn: f32, lean: f32| Part {
        arm: Some(Arm {
            foot: [x, 1.0, z],
            turn,
            lean,
        }),
        ..part(
            [-0.5; 3],
            [1.0, 5.0, 1.0],
            [4.0 * f32::from(index), 14.0],
            pose.plate,
        )
    };
    let post = |index: u8, x: f32, z: f32| {
        part(
            [x, 2.0, z],
            [1.0, 2.0, 1.0],
            [4.0 * f32::from(index), 20.0],
            pose.lamp,
        )
    };
    [
        part([-4.0, 0.0, -4.0], [8.0, 1.0, 8.0], [0.0; 2], pose.plate),
        arm(0, -3.0, -3.0, 45.0, -pose.lean),
        arm(1, -3.0, 3.0, -45.0, pose.lean),
        arm(2, 3.0, 3.0, 45.0, pose.lean),
        arm(3, 3.0, -3.0, -45.0, -pose.lean),
        part([-2.0, 1.0, -2.0], [4.0, 1.0, 4.0], [0.0, 9.0], pose.lamp),
        post(0, -2.0, -2.0),
        post(1, 1.0, -2.0),
        post(2, 1.0, 1.0),
        post(3, -2.0, 1.0),
    ]
}

/// A side of the cone: its corners in the block, and what they show of its picture.
pub type Side = ([[f64; 3]; 4], [[f32; 2]; 4]);

/// The cone's four sides: north, west, south, east. With the grid their feet are as wide as
/// their tops.
pub fn cone(grid: bool) -> [Side; 4] {
    let [begin, end] = if grid { [0.0, 1.0] } else { [0.25, 0.75] };
    // Along the side, from the block's edge inwards, and up.
    let side = [
        [end, 0.25, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [begin, 0.25, 0.0],
    ];
    let shown = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
    let north = |[along, inwards, up]: [f64; 3]| [along, SLAB + up, inwards];
    let west = |[along, inwards, up]: [f64; 3]| [inwards, SLAB + up, along];
    let south = |[along, inwards, up]: [f64; 3]| [along, SLAB + up, 1.0 - inwards];
    let east = |[along, inwards, up]: [f64; 3]| [1.0 - inwards, SLAB + up, along];
    [
        (side.map(north), shown),
        (side.map(west), shown),
        (side.map(south), shown),
        (side.map(east), shown),
    ]
}

/// The original draws a map over the cone it stands in, whatever is in front. Only a map with
/// ground this low reaches into the cone at all.
pub fn is_in_cone(lowest: f32) -> bool {
    f64::from(MAP + lowest) < SLAB + 1.0
}

/// The light the setting `brightness` gives the cone, 0 to 15; None for the world's.
pub fn cone_light(setting: i32) -> Option<i32> {
    (setting != -1).then(|| setting.clamp(0, 255) / 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rests_without_a_map() {
        assert_eq!(pose(false, 12_345), Pose::default());
        let parts = parts(Pose::default());
        assert!(parts.iter().all(|part| part.turn == 0.0));
    }

    #[test]
    fn it_moves_with_a_map() {
        let near = |a: f32, b: f64| (f64::from(a) - b.to_degrees()).abs() < 0.01;
        let now = pose(true, 100);
        assert!(near(now.plate, 1.0));
        assert!(near(now.lamp, 30.0 - 4.0 * TAU));
        assert!(near(now.lean, 0.25 * 0.5_f64.sin() + 0.25));
        for ticks in (0..5000).step_by(7).chain([i64::MAX, -5]) {
            let lean = f64::from(pose(true, ticks).lean);
            assert!((-0.001..=0.501_f64.to_degrees()).contains(&lean));
        }
    }

    #[test]
    fn opposite_arms_lean_against_each_other() {
        let parts = parts(Pose {
            plate: 1.0,
            lamp: 2.0,
            lean: 3.0,
        });
        let arms: Vec<_> = parts.iter().filter_map(|part| part.arm).collect();
        assert_eq!(
            arms.iter().map(|arm| arm.lean).collect::<Vec<_>>(),
            [-3.0, 3.0, 3.0, -3.0]
        );
        let turns: Vec<_> = parts.iter().map(|part| part.turn).collect();
        assert_eq!(turns, [1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0]);
    }

    #[test]
    fn the_cone_opens_upwards_to_the_blocks_edges() {
        let [north, west, south, east] = cone(false).map(|(corners, _)| corners);
        assert_eq!(north[0], [0.75, 0.5, 0.25]);
        assert_eq!(north[1], [1.0, 1.5, 0.0]);
        assert_eq!(west[3], [0.25, 0.5, 0.25]);
        assert_eq!(south[2], [0.0, 1.5, 1.0]);
        assert_eq!(east[0], [0.75, 0.5, 0.75]);
        let [north, ..] = cone(true).map(|(corners, _)| corners);
        assert_eq!([north[0], north[3]], [[1.0, 0.5, 0.25], [0.0, 0.5, 0.25]]);
    }

    #[test]
    fn only_deep_ground_is_in_the_cone() {
        assert!(is_in_cone(0.0) && is_in_cone(0.49));
        assert!(!is_in_cone(0.5) && !is_in_cone(1.0));
    }

    #[test]
    fn the_cones_own_light() {
        assert_eq!(
            [-1, -7, 0, 160, 999].map(cone_light),
            [None, Some(0), Some(0), Some(10), Some(15)]
        );
    }
}
