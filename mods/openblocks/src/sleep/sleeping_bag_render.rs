pub const SPRITE: &str = "openblocks:models/sleepingbag";
pub const TEXTURE: [f32; 2] = [128.0, 64.0];

pub type Cube = ([f32; 3], [f32; 3], [f32; 2]);

pub const BAG: Cube = ([-9.0, 0.0, -3.0], [18.0, 26.0, 7.0], [0.0, 0.0]);
pub const PILLOW: Cube = ([-8.0, -9.0, 0.0], [8.0, 18.0, 1.0], [50.0, 0.0]);

const BEHIND: f32 = 3.0 / 16.0;

pub fn on_pillow([x, y, z]: [f32; 3]) -> [f32; 3] {
    [-y, x, z + BEHIND]
}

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
