//! Nitor: the numbers of the wisps and sparkles that are all there is to see of the flame.
//!
//! Its light, shape and drop are in the block's JSON and loot table. It saves nothing.

pub const BLOCK: &str = "thaumrust_3:nitor";

/// One of the two kinds of wisp that rise from the middle of the flame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wisp {
    /// It is made in one tick of this many.
    pub one_in: i32,
    /// The width of the square around the middle that it drifts towards.
    spread: f32,
    pub size: f32,
    /// The number of its colour.
    pub color: i32,
    /// Negative: it rises.
    pub gravity: f32,
}

/// The large red one and the small yellow one.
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
    /// Where one from the flame at `pos` drifts to, by two draws of 0 to 1: level with the middle.
    pub fn target(&self, pos: [i32; 3], [x, z]: [f32; 2]) -> [f64; 3] {
        let off = |draw: f32| (draw - 0.5) * self.spread;
        around(pos, [off(x), 0.0, off(z)])
    }
}

pub const SPARKLE_SIZE: f32 = 1.0;
pub const SPARKLE_GRAVITY: f32 = 0.05;
/// The ticks a sparkle shows each of its three sprites.
pub const SPARKLE_FRAME_TICKS: i32 = 3;
const SPARKLE_TICKS: i32 = 3 * SPARKLE_FRAME_TICKS;

/// The speed of a sparkle from the middle, by two draws of 0 to 1 a direction.
pub fn sparkle_velocity(draws: [[f32; 2]; 3]) -> [f64; 3] {
    draws.map(|[a, b]| f64::from((a - b) / 3.0) / f64::from(SPARKLE_TICKS))
}

/// The middle of the block, where every particle starts.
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
