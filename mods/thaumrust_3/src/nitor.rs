pub const BLOCK: &str = "thaumrust_3:nitor";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wisp {
    pub one_in: i32,

    spread: f32,
    pub size: f32,

    pub color: i32,

    pub gravity: f32,
}

pub const WISPS: [Wisp; 2] = [
    Wisp {
        one_in: 3,
        spread: 0.4,
        size: 0.5,
        color: 4,
        gravity: -0.025,
    },
    Wisp {
        one_in: 5,
        spread: 0.2,
        size: 0.25,
        color: 1,
        gravity: -0.02,
    },
];

impl Wisp {
    pub fn target(&self, pos: [i32; 3], [x, z]: [f32; 2]) -> [f64; 3] {
        let off = |draw: f32| (draw - 0.5) * self.spread;
        around(pos, [off(x), 0.0, off(z)])
    }
}

pub const SPARKLE_SIZE: f32 = 1.0;
pub const SPARKLE_GRAVITY: f32 = 0.05;

pub const SPARKLE_FRAME_TICKS: i32 = 3;
const SPARKLE_TICKS: i32 = 3 * SPARKLE_FRAME_TICKS;

pub fn sparkle_velocity(draws: [[f32; 2]; 3]) -> [f64; 3] {
    draws.map(|[a, b]| f64::from((a - b) / 3.0) / f64::from(SPARKLE_TICKS))
}

pub fn middle(pos: [i32; 3]) -> [f64; 3] {
    around(pos, [0.0; 3])
}

fn around(pos: [i32; 3], off: [f32; 3]) -> [f64; 3] {
    std::array::from_fn(|i| f64::from(pos[i]) + 0.5 + f64::from(off[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [10, 64, -3];

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-6)
    }

    #[test]
    fn particles_start_in_the_middle() {
        assert_eq!(middle(POS), [10.5, 64.5, -2.5]);
    }

    #[test]
    fn the_large_wisp_drifts_over_0_3_to_0_7_and_the_small_one_over_0_4_to_0_6() {
        let [large, small] = WISPS;
        assert!(near(large.target(POS, [0.0, 1.0]), [10.3, 64.5, -2.3]));
        assert!(near(small.target(POS, [0.0, 1.0]), [10.4, 64.5, -2.4]));
        assert!(near(large.target(POS, [0.5; 2]), middle(POS)));
    }

    #[test]
    fn a_sparkle_goes_up_to_a_third_of_a_block_in_its_nine_ticks() {
        let velocity = sparkle_velocity([[1.0, 0.0], [0.0, 1.0], [0.4, 0.4]]);
        let way = velocity.map(|v| v * 9.0);
        assert!(near(way, [1.0 / 3.0, -1.0 / 3.0, 0.0]), "{way:?}");
    }
}
