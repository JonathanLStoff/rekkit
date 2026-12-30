//! The worn sleeping bag's looks (`ModelSleepingBag`), in the frame of the game's own models: 16 to
//! a block, y down, the front towards -z, the shoulders at 0.

pub const SPRITE: &str = "openblocks:models/sleepingbag";
pub const TEXTURE: [f32; 2] = [128.0, 64.0];

/// A box: its low corner, its size, where it begins on the texture.
pub type Cube = ([f32; 3], [f32; 3], [f32; 2]);

/// Round body and legs, a pixel wider than both arms.
pub const BAG: Cube = ([-9.0, 0.0, -3.0], [18.0, 26.0, 7.0], [0.0, 0.0]);
/// Behind the head, before it is turned.
pub const PILLOW: Cube = ([-8.0, -9.0, 0.0], [8.0, 18.0, 1.0], [50.0, 0.0]);

/// How far behind the middle the pillow is, in blocks.
const BEHIND: f32 = 3.0 / 16.0;

/// Where the pillow's corner `at` (in blocks) is once it is turned by a quarter and put in place.
pub fn on_pillow([x, y, z]: [f32; 3]) -> [f32; 3] {
    [-y, x, z + BEHIND]
}

/// How far a sleeper is lifted, in pixels to the front: the game lays the middle of the body on the
/// ground, and half the bag would be in it. The original draws its sleepers higher too.
pub const LIFT: f32 = BAG.0[2] + BAG.1[2];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pillow_lies_across_behind_the_head() {
        let low = PILLOW.0.map(|v| v / 16.0);
        let high: [f32; 3] = std::array::from_fn(|i| low[i] + PILLOW.1[i] / 16.0);
        let (a, b) = (on_pillow(low), on_pillow(high));
        let pixels = |v: f32| (v * 16.0).round() as i32;
        let width = [pixels(a[0].min(b[0])), pixels(a[0].max(b[0]))];
        assert_eq!(width, [-9, 9]);
        let height = [pixels(a[1].min(b[1])), pixels(a[1].max(b[1]))];
        assert_eq!(height, [-8, 0]);
        assert_eq!([pixels(a[2]), pixels(b[2])], [3, 4]);
    }

    #[test]
    fn a_lifted_bag_lies_on_the_ground() {
        assert_eq!(LIFT, 4.0);
    }
}
