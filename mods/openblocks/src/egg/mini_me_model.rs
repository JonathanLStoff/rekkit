//! The mini me's body (`ModelMiniMe`, `ModelBiped` for a child, `RendererLivingEntity`): a player's,
//! each box half a pixel wider all round, the head at three quarters and the rest at half its size.

/// Half a pixel more on each side.
const WIDER: f32 = 0.5;

/// A part: where it hangs, how it is turned about x, y and z (radians, z first), its box, and that
/// box's place on the 64 by 64 skin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub hangs_at: [f32; 3],
    pub turned: [f32; 3],
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    pub is_head: bool,
}

/// How it moves in this picture; degrees and ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub walked: f32,
    pub walks: f32,
    pub age: f32,
    /// The head against the body.
    pub yaw: f32,
    pub pitch: f32,
    pub ridden: bool,
}

pub fn parts(pose: Pose, slim: bool) -> [Part; 6] {
    // A child's legs go three times as fast.
    let step = pose.walked * 3.0 * 0.6662;
    let walks = pose.walks.min(1.0);
    let swing = step.cos() * walks;
    let sway = [
        (pose.age * 0.067).sin() * 0.05,
        (pose.age * 0.09).cos() * 0.05 + 0.05,
    ];
    let (mut right, mut left) = (
        [-swing + sway[0], 0.0, sway[1]],
        [swing - sway[0], 0.0, -sway[1]],
    );
    if pose.ridden {
        right = [-3.0, 0.0, -0.3];
        left = [-3.0, 0.0, 0.3];
    }
    let (arm, inner) = if slim { (3.0, -2.0) } else { (4.0, -3.0) };
    let part = |hangs_at, turned, at, size, offset| Part {
        hangs_at,
        turned,
        at,
        size,
        offset,
        is_head: false,
    };
    let look = [pose.pitch.to_radians(), pose.yaw.to_radians(), 0.0];
    let leg = [4.0, 12.0, 4.0];
    [
        Part {
            is_head: true,
            ..part([0.0; 3], look, [-4.0, -8.0, -4.0], [8.0; 3], [0.0, 0.0])
        },
        part(
            [0.0; 3],
            [0.0; 3],
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            [16.0, 16.0],
        ),
        part(
            [-5.0, 2.0, 0.0],
            right,
            [inner, -2.0, -2.0],
            [arm, 12.0, 4.0],
            [40.0, 16.0],
        ),
        part(
            [5.0, 2.0, 0.0],
            left,
            [-1.0, -2.0, -2.0],
            [arm, 12.0, 4.0],
            [32.0, 48.0],
        ),
        part(
            [-1.9, 12.0, 0.0],
            [swing * 1.4, 0.0, 0.0],
            [-2.0, 0.0, -2.0],
            leg,
            [0.0, 16.0],
        ),
        part(
            [1.9, 12.0, 0.0],
            [-swing * 1.4, 0.0, 0.0],
            [-2.0, 0.0, -2.0],
            leg,
            [16.0, 48.0],
        ),
    ]
}

impl Part {
    /// The size it is drawn at, and how far it is moved down at that size, in pixels.
    pub fn child(&self) -> (f32, f32) {
        if self.is_head {
            (0.75, 16.0)
        } else {
            (0.5, 24.0)
        }
    }

    /// A corner of its box, in blocks, moved out by the half pixel.
    pub fn widened(&self, corner: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| {
            let middle = (self.at[i] + self.size[i] / 2.0) / 16.0;
            corner[i] + WIDER / 16.0 * (corner[i] - middle).signum()
        })
    }
}

/// The degrees a dying one has tipped over.
pub fn tipped(death_time: f32) -> f32 {
    if death_time <= 0.0 {
        return 0.0;
    }
    ((death_time - 1.0).max(0.0) / 20.0 * 1.6).sqrt().min(1.0) * 90.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_go_up_when_it_is_ridden() {
        let pose = Pose {
            ridden: true,
            walks: 1.0,
            ..Pose::default()
        };
        let [_, _, right, left, ..] = parts(pose, false);
        assert_eq!(right.turned, [-3.0, 0.0, -0.3]);
        assert_eq!(left.turned, [-3.0, 0.0, 0.3]);
    }

    #[test]
    fn arms_and_legs_swing_against_each_other() {
        let pose = Pose {
            walks: 1.0,
            ..Pose::default()
        };
        let [_, _, right_arm, left_arm, right_leg, left_leg] = parts(pose, false);
        assert_eq!((right_arm.turned[0], left_arm.turned[0]), (-1.0, 1.0));
        assert!((right_leg.turned[0] - 1.4).abs() < 1e-6);
        assert_eq!(left_leg.turned[0], -right_leg.turned[0]);
    }

    #[test]
    fn slim_arms_are_three_wide_and_touch_the_body() {
        for (slim, wide) in [(true, 3.0), (false, 4.0)] {
            let [_, _, right, left, ..] = parts(Pose::default(), slim);
            assert_eq!((right.size[0], left.size[0]), (wide, wide));
            assert_eq!(right.hangs_at[0] + right.at[0] + wide, -4.0);
            assert_eq!(left.hangs_at[0] + left.at[0], 4.0);
        }
    }

    #[test]
    fn stands_on_its_feet_at_half_size() {
        let parts = parts(Pose::default(), false);
        let leg = parts[5];
        let (size, down) = leg.child();
        // 24 pixels under the model's root is the ground.
        let foot = size * (down + leg.hangs_at[1] + leg.at[1] + leg.size[1]);
        assert_eq!(foot, 24.0);
        let (size, down) = parts[0].child();
        assert_eq!(size * down, 12.0);
        // Its body begins where its head ends.
        assert_eq!(parts[1].child().0 * parts[1].child().1, 12.0);
    }

    #[test]
    fn a_box_grows_half_a_pixel_to_each_side() {
        let head = parts(Pose::default(), false)[0];
        let low = head.widened([-0.25, -0.5, -0.25]);
        let high = head.widened([0.25, 0.0, 0.25]);
        assert_eq!(low, [-0.28125, -0.53125, -0.28125]);
        assert_eq!(high, [0.28125, 0.03125, 0.28125]);
    }

    #[test]
    fn a_dying_one_tips_over() {
        assert_eq!(tipped(0.0), 0.0);
        assert_eq!(tipped(20.0), 90.0);
    }
}
