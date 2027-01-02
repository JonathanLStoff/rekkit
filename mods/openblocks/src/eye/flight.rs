pub use crate::crane::smooth::{near, Smoother, Step, CLIENT, SERVER};
pub use crate::maps::cartographer::EYES;

const AHEAD: f64 = 0.75;
const FAR: f64 = 6.0;
const NEAR: f64 = 16.0;
const DIVE: f64 = 4.0;
const TICKS: i32 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throw {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub turned: [f32; 2],
}

pub fn throw(owner: [f64; 3], yaw: f32, structure: [i32; 3]) -> Throw {
    let [x, feet, z] = owner;
    let y = feet + EYES;
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let from = [x - AHEAD * sin, y, z + AHEAD * cos];
    let [dx, dz] = [f64::from(structure[0]) - x, f64::from(structure[2]) - z];
    let distance = dx.hypot(dz);
    if distance < NEAR {
        return Throw {
            from,
            to: [x, y - DIVE, z],
            turned: [0.0, 90.0],
        };
    }
    Throw {
        from,
        to: [x + FAR * dx / distance, y, z + FAR * dz / distance],
        turned: [dx.atan2(dz).to_degrees() as f32, 0.0],
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Life(i32);

impl Life {
    pub const THROWN: Self = Self(TICKS);

    pub fn tick(&mut self) -> bool {
        let goes_on = self.0 >= 0;
        self.0 = self.0.saturating_sub(1);
        goes_on
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    }

    #[test]
    fn it_starts_before_the_eyes_of_its_owner() {
        for (yaw, x, z) in [
            (0.0, 0.0, 0.75),
            (90.0, -0.75, 0.0),
            (180.0, 0.0, -0.75),
            (-90.0, 0.75, 0.0),
        ] {
            let from = throw([10.0, 64.0, -5.0], yaw, [500, 0, 0]).from;
            assert!(is(from, [10.0 + x, 65.62, -5.0 + z]), "{yaw}: {from:?}");
        }
    }

    #[test]
    fn it_flies_six_blocks_towards_a_structure_far_away() {
        for (to, x, z, yaw) in [
            ([0, 0, 100], 0.0, 6.0, 0.0),
            ([100, 0, 0], 6.0, 0.0, 90.0),
            ([0, 0, -100], 0.0, -6.0, 180.0),
            ([-100, 0, 0], -6.0, 0.0, -90.0),
            ([30, 90, -40], 3.6, -4.8, 143.130_1),
        ] {
            let eye = throw([0.0, 64.0, 0.0], 33.0, to);
            assert!(is(eye.to, [x, 65.62, z]), "{to:?}: {eye:?}");
            assert!((eye.turned[0] - yaw).abs() < 1e-3 && eye.turned[1] == 0.0);
        }
    }

    #[test]
    fn it_dives_beside_a_structure_and_right_on_one() {
        for structure in [[15, 0, 0], [0, 200, -15], [0, 0, 0]] {
            let eye = throw([0.0, 64.0, 0.0], 0.0, structure);
            assert!(is(eye.to, [0.0, 61.62, 0.0]));
            assert_eq!(eye.turned, [0.0, 90.0]);
        }
        assert_eq!(throw([0.0; 3], 0.0, [16, 0, 0]).turned, [90.0, 0.0]);
    }

    #[test]
    fn a_thrown_one_ends_in_its_62nd_tick_and_a_loaded_one_in_its_second() {
        let lasts = |mut life: Life| (1..).find(|_| !life.tick());
        assert_eq!(lasts(Life::THROWN), Some(62));
        assert_eq!(lasts(Life::default()), Some(2));
    }

    #[test]
    fn it_is_there_long_before_its_end() {
        let eye = throw([0.0; 3], 0.0, [0, 0, -100]);
        let mut at = eye.from;
        let ticks = (1..).find(|_| match SERVER.step(at, eye.to) {
            Step::Jump => true,
            Step::Move(way) => {
                assert!(way.iter().all(|by| by.abs() <= 2.5));
                at = std::array::from_fn(|i| at[i] + way[i]);
                false
            }
        });
        assert!(ticks.is_some_and(|ticks| ticks < 20) && near(at, eye.to));
    }
}
