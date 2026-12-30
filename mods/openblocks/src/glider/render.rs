//! How a glider and its player look (`EntityHangGliderRenderer`, `GliderPlayerRenderHandler`,
//! `ItemRendererHangGlider`).
//!
//! Places are in blocks in the player's own frame: x to its right, y up, z behind it.

use super::entity::{EYES, HIGHER};

/// Half the width and the length of the wing.
const HALF: f32 = 2.4;
/// Folded on the back it is this much smaller.
const FOLDED: f32 = 0.4;
/// How far a flying player leans forward, in degrees.
pub const LEAN: f32 = 75.0;

/// Through whose eyes a glider is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// The player's own, through their own eyes.
    Own,
    /// The player's own, from outside.
    OwnOutside,
    Others,
}

/// The wing's corners from the player's feet, or from the eyes for [`Seen::Own`]: front left, back
/// left, back right, front right, as seen from above. The picture's top is the front. None where it
/// is not drawn.
pub fn corners(seen: Seen, deployed: bool) -> Option<[[f32; 3]; 4]> {
    #[expect(clippy::cast_possible_truncation, reason = "heights over the feet")]
    let [eyes, over] = [EYES, HIGHER].map(|v| v as f32);
    let [x, y, z] = match (seen, deployed) {
        (Seen::Own, false) => return None,
        (Seen::Own, true) => [0.0, 0.2, 0.0],
        (Seen::OwnOutside, false) => [0.0, eyes - 0.2, 0.3],
        (Seen::OwnOutside, true) => [0.0, eyes - 0.8, -1.0],
        (Seen::Others, false) => [0.0, over + 0.2, 0.3],
        (Seen::Others, true) => [0.0, over - 0.5, -1.0],
    };
    let flat = [[-HALF, -HALF], [-HALF, HALF], [HALF, HALF], [HALF, -HALF]];
    Some(flat.map(|[right, back]| {
        if deployed {
            [x + right, y, z + back]
        } else {
            // On its back end, the front up.
            [x + right * FOLDED, y - back * FOLDED, z]
        }
    }))
}

/// `corners` in the world, from `at`, for a body turned to `yaw`.
pub fn turned(corners: [[f32; 3]; 4], yaw: f32, at: [f64; 3]) -> [[f64; 3]; 4] {
    let (sin, cos) = f64::from(180.0 - yaw).to_radians().sin_cos();
    corners.map(|corner| {
        let [x, y, z] = corner.map(f64::from);
        [
            at[0] + x * cos + z * sin,
            at[1] + y,
            at[2] + z * cos - x * sin,
        ]
    })
}

/// The yaw at a part of a tick, the short way round.
pub fn between(before: f32, now: f32, partial: f32) -> f32 {
    let turn = (now - before + 180.0).rem_euclid(360.0) - 180.0;
    before + partial * turn
}

/// How bright the wing over one's own eyes is, 0 to 1. Only there the game does not light it.
/// `sun` is 1 by day and 0 by night.
pub fn brightness(block: i32, sky: i32, sun: f32) -> f32 {
    let lit = |light: i32| {
        #[expect(clippy::cast_precision_loss, reason = "0 to 15")]
        let part = light.clamp(0, 15) as f32 / 15.0;
        part / (4.0 - 3.0 * part)
    };
    // The moon leaves a fifth.
    let sky = lit(sky) * (0.2 + 0.8 * sun.clamp(0.0, 1.0));
    (0.05 + 0.95 * lit(block).max(sky)).min(1.0)
}

/// How much sun there is at a time of day.
pub fn sun(time: i64) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "less than a day")]
    let time = time.rem_euclid(24_000) as f32;
    let angle = (time - 6000.0) / 24_000.0 * std::f32::consts::TAU;
    (angle.cos() * 2.0 + 0.5).clamp(0.0, 1.0)
}

/// Turning the model about its middle, 12 pixels over the feet, instead of about its feet: the
/// turn about x in radians, and how far it moves down and back, in pixels.
pub fn lean() -> [f32; 3] {
    const MIDDLE: f32 = 12.0;
    let angle = LEAN.to_radians();
    let (sin, cos) = angle.sin_cos();
    [angle, MIDDLE * (1.0 - cos), -MIDDLE * sin]
}

/// An arm's turn about x without the swing of a walk. `turn` is what the game made of it: the swing
/// whole in an empty hand, and half in one that holds something, which is a little raised too.
pub fn still_arm(turn: f32, right: bool, walked: f32, speed: f32) -> f32 {
    const RAISED: f32 = -std::f32::consts::PI / 10.0;
    let side = if right { std::f32::consts::PI } else { 0.0 };
    let swing = (walked * 0.6662 + side).cos() * speed;
    let (empty, holding) = (turn - swing, turn - swing / 2.0);
    if (holding - RAISED).abs() < empty.abs() {
        holding
    } else {
        empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn the_wing_is_flat_over_a_flying_player() {
        for (seen, y, z) in [
            (Seen::Own, 0.2, 0.0),
            (Seen::OwnOutside, 0.82, -1.0),
            (Seen::Others, 0.7, -1.0),
        ] {
            let [front_left, back_left, back_right, _] = corners(seen, true).expect("drawn");
            let wing = [front_left, back_left, back_right].map(|c| c.map(f64::from));
            assert!(near(wing[0], [-2.4, y, z - 2.4]), "{seen:?}");
            assert!(near(wing[1], [-2.4, y, z + 2.4]), "{seen:?}");
            assert!(near(wing[2], [2.4, y, z + 2.4]), "{seen:?}");
        }
    }

    #[test]
    fn on_the_ground_it_hangs_on_the_back_and_its_owner_does_not_see_it() {
        assert_eq!(corners(Seen::Own, false), None);
        for (seen, y) in [(Seen::OwnOutside, 1.42), (Seen::Others, 1.4)] {
            let wing = corners(seen, false).expect("drawn");
            let wing = wing.map(|c| c.map(f64::from));
            assert!(near(wing[0], [-0.96, y + 0.96, 0.3]), "{seen:?}");
            assert!(near(wing[2], [0.96, y - 0.96, 0.3]), "{seen:?}");
        }
    }

    #[test]
    fn its_front_is_where_the_body_faces() {
        let wing = corners(Seen::Own, true).expect("drawn");
        let front = |yaw: f32| {
            let [a, _, _, b] = turned(wing, yaw, [10.0, 5.0, 10.0]);
            [(a[0] + b[0]) / 2.0, a[1], (a[2] + b[2]) / 2.0]
        };
        assert!(near(front(0.0), [10.0, 5.2, 12.4]));
        assert!(near(front(90.0), [7.6, 5.2, 10.0]));
        assert!(near(front(180.0), [10.0, 5.2, 7.6]));
    }

    #[test]
    fn the_yaw_goes_the_short_way() {
        assert_eq!(between(170.0, -170.0, 0.5), 180.0);
        assert_eq!(between(-170.0, 170.0, 0.5), -180.0);
        assert_eq!(between(10.0, 20.0, 0.25), 12.5);
    }

    #[test]
    fn the_feet_stay_where_they_are_when_the_body_leans() {
        let [angle, down, back] = lean();
        let (sin, cos) = angle.sin_cos();
        // The feet are 12 pixels under the middle, y down.
        assert!((12.0 * cos + down - 12.0).abs() < 1e-4);
        assert!((12.0 * sin + back).abs() < 1e-4);
        // The head goes forward, which is -z.
        assert!(-12.0 * sin + back < -23.0);
    }

    #[test]
    fn arms_hang_still() {
        let raised = -std::f32::consts::PI / 10.0;
        for walked in [0.0, 1.3, 4.0, 7.7] {
            for speed in [0.0, 0.5, 1.0] {
                for right in [false, true] {
                    let side = if right { std::f32::consts::PI } else { 0.0 };
                    let swing = (walked * 0.6662_f32 + side).cos() * speed;
                    let empty = still_arm(swing, right, walked, speed);
                    assert!(empty.abs() < 1e-5, "{walked} {speed}");
                    let holding = still_arm(swing * 0.5 + raised, right, walked, speed);
                    assert!((holding - raised).abs() < 1e-5, "{walked} {speed}");
                }
            }
        }
    }

    #[test]
    fn day_is_bright_and_night_is_not() {
        assert!((brightness(0, 15, sun(6000)) - 1.0).abs() < 1e-6);
        assert!(brightness(0, 15, sun(18_000)) < 0.3);
        assert!((brightness(15, 0, 0.0) - 1.0).abs() < 1e-6);
        assert!(brightness(0, 0, 1.0) < 0.1);
    }
}
