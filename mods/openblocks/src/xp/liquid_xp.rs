pub const XP_PER_BOTTLE: u32 = 8;

fn divisor(ratio: i32) -> u32 {
    u32::try_from(ratio).unwrap_or(0).max(1)
}

pub fn liquid_to_xp(mb: u32, ratio: i32) -> u32 {
    mb / divisor(ratio)
}

pub fn xp_to_liquid(points: u32, ratio: i32) -> u32 {
    points.saturating_mul(divisor(ratio))
}

pub fn level_to_liquid(level: u32, ratio: i32) -> u32 {
    xp_to_liquid(experience_for_level(level), ratio)
}

pub fn experience_for_level(level: u32) -> u32 {
    let level = u128::from(level);
    let points = match level {
        0..=15 => level * 17,
        16..=30 => (3 * level * level + 720 - 59 * level) / 2,
        _ => (7 * level * level + 4440 - 303 * level) / 2,
    };
    u32::try_from(points).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_mb_make_a_point_and_less_make_none() {
        assert_eq!(liquid_to_xp(0, 20), 0);
        assert_eq!(liquid_to_xp(19, 20), 0);
        assert_eq!(liquid_to_xp(20, 20), 1);
        assert_eq!(liquid_to_xp(999, 20), 49);
        assert_eq!(xp_to_liquid(7, 20), 140);
    }

    #[test]
    fn there_and_back_never_gives_more() {
        for ratio in [1, 3, 20, 1000] {
            for mb in 0..5000 {
                assert!(xp_to_liquid(liquid_to_xp(mb, ratio), ratio) <= mb);
            }
            for points in 0..500 {
                assert_eq!(liquid_to_xp(xp_to_liquid(points, ratio), ratio), points);
            }
        }
    }

    #[test]
    fn levels_take_17_points_each_up_to_16_and_more_from_there() {
        let points = [0, 1, 15, 16, 30, 31, 45].map(experience_for_level);
        assert_eq!(points, [0, 17, 255, 272, 825, 887, 2490]);
        assert_eq!(level_to_liquid(45, 20), 49_800);
    }

    #[test]
    fn no_setting_and_no_amount_overflows() {
        assert_eq!(xp_to_liquid(u32::MAX, i32::MAX), u32::MAX);
        assert_eq!(liquid_to_xp(5, 0), 5);
        assert_eq!(liquid_to_xp(5, -3), 5);
        assert_eq!(experience_for_level(u32::MAX), u32::MAX);
    }
}
