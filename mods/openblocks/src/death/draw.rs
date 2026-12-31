#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub texture: [f32; 2],
}

pub const STONE: Slab = Slab {
    at: [-6.0, -15.0, -1.0],
    size: [12.0, 15.0, 2.0],
    texture: [64.0, 0.0],
};
pub const LEAN: [f32; 2] = [-4.260_36, 2.130_18];

pub const EARTH: Slab = Slab {
    at: [-8.0, 0.0, -8.0],
    size: [16.0, 1.0, 16.0],
    texture: [0.0, 0.0],
};
pub const EARTH_AT: [f32; 3] = [0.0, 15.0, 0.0];

pub fn stone_at(on_soil: bool) -> [f32; 3] {
    [0.0, if on_soil { 15.5 } else { 16.5 }, 6.0]
}

pub fn name_at(on_soil: bool) -> [f32; 3] {
    if on_soil {
        [0.0, 0.3, 0.36]
    } else {
        [0.0, 0.35, 0.34]
    }
}
pub const NAME_LEAN: [f32; 2] = [-5.0, 2.0];

pub fn name_scale(width: f32) -> f32 {
    if width > 0.0 {
        (0.5 / width).min(0.02)
    } else {
        0.02
    }
}

pub fn day(ticks: i64) -> String {
    let tenths = (ticks.max(0) + 1200) / 2400;
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_as_wide_as_the_stone_at_most() {
        assert_eq!(name_scale(10.0), 0.02);
        assert_eq!(name_scale(25.0), 0.02);
        assert_eq!(name_scale(100.0) * 100.0, 0.5);
        assert_eq!(name_scale(0.0), 0.02);
    }

    #[test]
    fn a_day_has_one_digit_after_the_point() {
        let days = [0, 1199, 1200, 6000, 24_000, 22_800, 240_000, -5].map(day);
        assert_eq!(
            days,
            ["0.0", "0.0", "0.1", "0.3", "1.0", "1.0", "10.0", "0.0"]
        );
    }
}
