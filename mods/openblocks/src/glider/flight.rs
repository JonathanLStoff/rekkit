//! The flight's numbers (`EntityHangGlider.onUpdate`). They move the player, not the glider: each
//! tick in which the player falls faster than the glider last let them, the fall is set to what the
//! glider allows and a push is added to where the player looks.

/// Added to the player's motion each such tick, in blocks a tick. The air's own drag alone keeps
/// it at a speed.
const PUSH: f64 = 0.03;
const PUSH_SNEAKING: f64 = 0.1;
/// The vertical speed in still air.
const SINK: f64 = -0.052;
const SINK_SNEAKING: f64 = -0.176;
/// However strong the downdraft, a glider sinks no faster.
pub const SINK_MOST: f64 = -0.32;
/// How much of the air's own movement a glider takes on, going up and going down.
const RISES_WITH: f64 = 0.4;
const SINKS_WITH: f64 = 0.32;

/// What a player's flight remembers from tick to tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    last: f64,
}

/// The vertical speed a glider allows in air that moves with `noise`.
pub fn target(sneaking: bool, noise: f64) -> f64 {
    let sink = if sneaking { SINK_SNEAKING } else { SINK };
    let part = if noise >= 0.0 { RISES_WITH } else { SINKS_WITH };
    (sink + noise * part).max(SINK_MOST)
}

/// The push of a tick along x and z for a head turned to `yaw`.
pub fn push(sneaking: bool, yaw: f32) -> [f64; 2] {
    let speed = if sneaking { PUSH_SNEAKING } else { PUSH };
    let (sin, cos) = f64::from(yaw + 90.0).to_radians().sin_cos();
    [cos * speed, sin * speed]
}

impl Flight {
    /// Whether the glider acts on a player who moves up or down by `vertical`: not on one who rises
    /// or falls more slowly than it let them last.
    pub fn acts(&self, vertical: f64) -> bool {
        vertical < self.last
    }

    /// One tick in the air: the player's new motion, or None when the glider leaves it alone.
    /// `noise` is asked only when it acts.
    pub fn tick(
        &mut self,
        motion: [f64; 3],
        yaw: f32,
        sneaking: bool,
        noise: impl FnOnce() -> f64,
    ) -> Option<[f64; 3]> {
        if !self.acts(motion[1]) {
            return None;
        }
        let vertical = target(sneaking, noise());
        self.last = vertical;
        let [x, z] = push(sneaking, yaw);
        Some([motion[0] + x, vertical, motion[2] + z])
    }
}

/// The vertical speeds the variometer has not heard of yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    ticks: u8,
    sum: f64,
}

impl Window {
    const TICKS: u8 = 5;

    pub const fn new() -> Self {
        Self { ticks: 0, sum: 0.0 }
    }

    /// Every fifth tick what the variometer is told. The original adds five ticks and divides by
    /// four, and so its tone is a quarter too far from the middle.
    pub fn add(&mut self, vertical: f64) -> Option<f64> {
        self.ticks += 1;
        self.sum += vertical;
        if self.ticks < Self::TICKS {
            return None;
        }
        let told = self.sum / 4.0;
        *self = Self::default();
        Some(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn in_still_air_it_sinks_slowly_and_faster_when_sneaking() {
        assert_eq!(target(false, 0.0), -0.052);
        assert_eq!(target(true, 0.0), -0.176);
    }

    #[test]
    fn it_rises_with_four_tenths_and_sinks_with_less_down_to_the_floor() {
        assert!(near(target(false, 0.5), 0.148));
        assert!(near(target(true, 0.5), 0.024));
        assert!(near(target(false, -0.5), -0.212));
        assert_eq!(target(true, -0.5), -0.32);
        assert_eq!(target(false, -0.75 * 2.0), -0.32);
    }

    #[test]
    fn the_push_goes_where_the_head_looks() {
        for (yaw, [x, z]) in [
            (0.0, [0.0, 1.0]),
            (90.0, [-1.0, 0.0]),
            (180.0, [0.0, -1.0]),
            (-90.0, [1.0, 0.0]),
        ] {
            let slow = push(false, yaw);
            assert!(near(slow[0], x * 0.03) && near(slow[1], z * 0.03), "{yaw}");
            let fast = push(true, yaw);
            assert!(near(fast[0], x * 0.1) && near(fast[1], z * 0.1), "{yaw}");
        }
    }

    #[test]
    fn it_acts_only_on_a_fall_faster_than_its_last_target() {
        let mut flight = Flight::default();
        assert_eq!(flight.tick([0.0, 0.0, 0.0], 0.0, false, || 0.0), None);
        assert_eq!(flight.tick([0.0, 0.42, 0.0], 0.0, false, || 0.0), None);
        let [_, y, z] = flight
            .tick([0.0, -0.01, 0.2], 0.0, false, || 0.0)
            .expect("a fall");
        assert_eq!(y, -0.052);
        assert!(near(z, 0.23));
        // Now the last target is the limit, not 0.
        assert!(!flight.acts(-0.052) && !flight.acts(-0.01));
        assert!(flight.acts(-0.0521));
    }

    #[test]
    fn the_air_is_asked_only_when_it_acts() {
        let mut flight = Flight::default();
        let asked = flight.tick([0.0; 3], 0.0, false, || panic!("not asked"));
        assert_eq!(asked, None);
    }

    /// The game moves the player, then takes the gravity and the drag off the motion.
    fn fly(ticks: u32, sneaking: bool) -> [f64; 2] {
        let mut flight = Flight::default();
        let (mut motion, mut at) = ([0.0; 3], [0.0; 2]);
        for _ in 0..ticks {
            motion[1] = (motion[1] - 0.08) * 0.98;
            motion[2] *= 0.91;
            if let Some(new) = flight.tick(motion, 0.0, sneaking, || 0.0) {
                motion = new;
            }
            at[0] += motion[2];
            at[1] += motion[1];
        }
        at
    }

    #[test]
    fn a_hundred_ticks_of_flight() {
        let [far, down] = fly(100, false);
        assert!(near(down, -5.2) && (29.0..31.0).contains(&far), "{far}");
        let [far, down] = fly(100, true);
        assert!(near(down, -17.6) && (99.0..101.0).contains(&far), "{far}");
    }

    #[test]
    fn five_ticks_are_told_as_four() {
        let mut window = Window::default();
        for _ in 0..4 {
            assert_eq!(window.add(-0.1), None);
        }
        assert!(near(window.add(-0.1).expect("the fifth"), -0.125));
        assert_eq!(window, Window::default());
    }
}
