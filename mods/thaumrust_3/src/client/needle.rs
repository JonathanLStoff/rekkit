//! The Thaumometer's needle (`HandheldItemRenderer#renderThaumometer`): where it points and how it gets there.
//!
//! The original moved it by a 33rd of the way each frame. Here the same share is taken for each 60th of a
//! second, so that it turns equally fast at any frame rate.

use std::f32::consts::PI;

/// Frames a second that the original's speed is taken at.
const FRAMES_PER_SECOND: f32 = 60.0;
/// What is left of the way after one frame.
const LEFT_PER_FRAME: f32 = 32.0 / 33.0;
/// The needle moves only while it is drawn. A longer gap than this is a time it was put away.
const LONGEST_FRAME: f32 = 0.25;
/// Half of the way the needle bobs, in blocks of its own scale.
const BOB: f32 = 0.015;
/// How far the map pose tips what is held when the player looks ahead, in degrees.
pub const FULL_TILT: f32 = -85.0;

/// The needle's two angles in degrees: `turn` about the dial's axis, `tip` out of its plane.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Angles {
    pub turn: f32,
    pub tip: f32,
}

/// The player's eyes and view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub eye: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// How far a held map is tipped away, from 0 (looking down at it) to 1 (looking ahead or up).
pub fn map_tilt(pitch: f32) -> f32 {
    let ahead = (1.1 - pitch / 45.0).clamp(0.0, 1.0);
    0.5 - (ahead * PI).cos() * 0.5
}

/// How high the needle floats `ticks` into the game, 0 to 0.03.
pub fn bob(ticks: f64) -> f32 {
    ((ticks / 5.0).sin() as f32 + 1.0) * BOB
}

/// The angles that point at `node`; `tilt` is [`map_tilt`]'s, `bob` [`bob`]'s.
pub fn aim(node: [f32; 3], view: View, tilt: f32, bob: f32) -> Angles {
    let [x, y, z] = std::array::from_fn(|i| f64::from(node[i]) - view.eye[i]);
    let heading = z.atan2(x).to_degrees() as f32;
    // 0 straight above, 90 level, 180 straight below.
    let from_above = x.hypot(z).atan2(y + f64::from(bob)).to_degrees() as f32;
    Angles {
        turn: (heading - view.yaw + 90.0).rem_euclid(360.0),
        tip: half_turn(from_above - view.pitch + tilt * FULL_TILT),
    }
}

/// The same angle between -180 and 180.
fn half_turn(degrees: f32) -> f32 {
    if degrees < -180.0 {
        degrees + 360.0
    } else if degrees > 180.0 {
        degrees - 360.0
    } else {
        degrees
    }
}

impl Angles {
    /// Moves towards `goal` for `seconds`. As in the original it never takes the short way through 0 and 360.
    pub fn ease(&mut self, goal: Angles, seconds: f32) {
        let seconds = if (0.0..=LONGEST_FRAME).contains(&seconds) {
            seconds
        } else {
            1.0 / FRAMES_PER_SECOND
        };
        let share = 1.0 - LEFT_PER_FRAME.powf(seconds * FRAMES_PER_SECOND);
        self.turn += (goal.turn - self.turn) * share;
        self.tip += (goal.tip - self.tip) * share;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn view(yaw: f32, pitch: f32) -> View {
        View {
            eye: [100.0, 65.0, -20.0],
            yaw,
            pitch,
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    fn aimed(offset: [f32; 3], view: View) -> Angles {
        let node = [100.0 + offset[0], 65.0 + offset[1], -20.0 + offset[2]];
        aim(node, view, 0.0, 0.0)
    }

    #[test]
    fn turn_is_measured_from_behind_the_player() {
        // Yaw 0 looks to +z. Half a turn is ahead, as the picture hangs upside down in the map pose.
        assert!(near(aimed([0.0, 0.0, 9.0], view(0.0, 0.0)).turn, 180.0));
        assert!(near(aimed([9.0, 0.0, 0.0], view(0.0, 0.0)).turn, 90.0));
        assert!(near(aimed([-9.0, 0.0, 0.0], view(0.0, 0.0)).turn, 270.0));
        // The same node after turning to it.
        assert!(near(aimed([-9.0, 0.0, 0.0], view(90.0, 0.0)).turn, 180.0));
    }

    #[test]
    fn turn_stays_in_one_circle_for_any_yaw() {
        for yaw in [-1000.0, -270.0, 0.0, 359.0, 5000.0] {
            let turn = aimed([3.0, 1.0, -4.0], view(yaw, 0.0)).turn;
            assert!((0.0..=360.0).contains(&turn), "{yaw}: {turn}");
        }
        let once = aimed([3.0, 1.0, -4.0], view(30.0, 0.0)).turn;
        let round = aimed([3.0, 1.0, -4.0], view(390.0, 0.0)).turn;
        assert!(near(once, round));
    }

    #[test]
    fn tip_follows_height_and_pitch() {
        assert!(near(aimed([0.0, 0.0, 9.0], view(0.0, 0.0)).tip, 90.0));
        assert!(near(aimed([0.0, 9.0, 9.0], view(0.0, 0.0)).tip, 45.0));
        assert!(near(aimed([0.0, -9.0, 9.0], view(0.0, 0.0)).tip, 135.0));
        assert!(near(aimed([0.0, 0.0, 9.0], view(0.0, 60.0)).tip, 30.0));
        // Below and looking up: past half a turn it comes round from the other side.
        assert!(near(aimed([0.0, -9.0, 0.0], view(0.0, -90.0)).tip, -90.0));
    }

    #[test]
    fn tip_takes_the_tilt_of_the_dial_back() {
        let node = [100.0, 65.0, -11.0];
        assert!(near(aim(node, view(0.0, 0.0), 1.0, 0.0).tip, 5.0));
        // The bob lifts the node a little.
        let close = [100.0, 65.0, -19.0];
        assert!(aim(close, view(0.0, 0.0), 1.0, 0.03).tip < 5.0);
    }

    #[test]
    fn a_node_at_the_eye_gives_numbers() {
        let angles = aimed([0.0; 3], view(0.0, 0.0));
        assert!(angles.turn.is_finite() && angles.tip.is_finite());
    }

    #[test]
    fn one_frame_moves_a_thirty_third() {
        let mut needle = Angles::default();
        let goal = Angles {
            turn: 330.0,
            tip: -33.0,
        };
        needle.ease(goal, FRAME);
        assert!(near(needle.turn, 10.0) && near(needle.tip, -1.0));
    }

    #[test]
    fn the_frame_rate_does_not_change_the_speed() {
        let goal = Angles {
            turn: 300.0,
            tip: 60.0,
        };
        let after_a_second = |frames: u16| {
            let mut needle = Angles::default();
            for _ in 0..frames {
                needle.ease(goal, 1.0 / f32::from(frames));
            }
            needle
        };
        let expected = 300.0 * (1.0 - (32.0_f32 / 33.0).powi(60));
        for frames in [20, 60, 144, 240] {
            let turn = after_a_second(frames).turn;
            assert!((turn - expected).abs() < 0.1, "{frames}: {turn}");
        }
    }

    #[test]
    fn without_a_node_both_angles_go_back_to_rest() {
        for tip in [80.0, -80.0] {
            let mut needle = Angles { turn: 270.0, tip };
            for _ in 0..600 {
                needle.ease(Angles::default(), FRAME);
            }
            assert!(near(needle.turn, 0.0) && near(needle.tip, 0.0));
        }
    }

    #[test]
    fn time_put_away_counts_as_one_frame() {
        let goal = Angles {
            turn: 330.0,
            tip: 0.0,
        };
        for gap in [5.0, 3600.0, -1.0, f32::NAN] {
            let mut needle = Angles::default();
            needle.ease(goal, gap);
            assert!(near(needle.turn, 10.0), "{gap}");
        }
    }

    #[test]
    fn bob_stays_between_0_and_3_hundredths() {
        let heights: Vec<f32> = (0..200).map(|tick| bob(f64::from(tick))).collect();
        assert!(heights.iter().all(|h| (0.0..=0.03).contains(h)));
        assert!(heights.iter().any(|h| *h > 0.029) && heights.iter().any(|h| *h < 0.001));
        assert!(near(bob(0.0), 0.015));
    }

    #[test]
    fn a_map_lies_flat_ahead_and_faces_a_player_looking_down() {
        for (pitch, tilt) in [
            (-90.0, 1.0),
            (0.0, 1.0),
            (4.5, 1.0),
            (27.0, 0.5),
            (60.0, 0.0),
        ] {
            assert!(near(map_tilt(pitch), tilt), "{pitch}");
        }
    }
}
