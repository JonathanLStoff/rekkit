pub fn due(ticks: i32, every: i32) -> bool {
    every != 0 && ticks.wrapping_rem(every) == 0
}

pub fn hits(chance: i32, drawn: f64) -> bool {
    chance > 0 && drawn < 1.0 / f64::from(chance)
}

pub fn draws(range: i32) -> i32 {
    range.clamp(0, 1024) * 2 + 1
}

pub fn offset(range: i32, drawn: i32) -> i32 {
    drawn - range.clamp(0, 1024)
}

pub fn cells([x, y, z]: [i32; 3], [east, south]: [i32; 2]) -> [[i32; 3]; 3] {
    [-1, 0, 1].map(|up| [x + east, y + up, z + south])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_counts_from_the_first_tick() {
        let days: Vec<_> = (0..1300).filter(|&t| due(t, 600)).collect();
        assert_eq!(days, [0, 600, 1200]);
        assert!(due(0, 20) && !due(19, 20) && due(20, 20));
        assert!(due(40, -20) && !due(41, -20) && due(i32::MIN, -1));
    }

    #[test]
    fn nothing_is_never() {
        assert!((0..2000).all(|t| !due(t, 0)));
        assert!(!hits(0, 0.0) && !hits(-3, 0.0));
    }

    #[test]
    fn a_chance_is_one_in_so_many() {
        assert!(hits(1, 0.999_999));
        assert!(hits(500, 0.0019) && !hits(500, 0.002));
        assert!(hits(200, 0.0049) && !hits(200, 0.005));
    }

    #[test]
    fn feeds_nine_by_nine_and_three_high() {
        let reach = |range| {
            let all: Vec<_> = (0..draws(range)).map(|n| offset(range, n)).collect();
            (all[0], all[all.len() - 1], all.len())
        };
        assert_eq!(reach(4), (-4, 4, 9));
        assert_eq!(reach(0), (0, 0, 1));
        assert_eq!(reach(-7), (0, 0, 1));
        assert!(draws(i32::MAX) > 0);
        assert_eq!(
            cells([10, 64, 10], [-4, 4]),
            [[6, 63, 14], [6, 64, 14], [6, 65, 14]]
        );
    }
}
