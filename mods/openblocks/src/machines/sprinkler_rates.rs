//! When the sprinkler takes bone meal and water, and which cells it feeds (`TileEntitySprinkler`).
//! A rate or chance of 0 means never; the original divides by it and crashes.

/// Whether a thing done `every` so many ticks is done in tick `ticks` of the sprinkler. The first
/// tick is number 0 and does everything.
pub fn due(ticks: i32, every: i32) -> bool {
    every != 0 && ticks.wrapping_rem(every) == 0
}

/// Whether a chance of one in `chance` comes true, `drawn` being from 0 up to 1.
pub fn hits(chance: i32, drawn: f64) -> bool {
    chance > 0 && drawn < 1.0 / f64::from(chance)
}

/// How many numbers `offset` is drawn from, and so how far from the sprinkler it feeds.
pub fn draws(range: i32) -> i32 {
    range.clamp(0, 1024) * 2 + 1
}

/// `drawn` out of `draws(range)`, as blocks from the sprinkler.
pub fn offset(range: i32, drawn: i32) -> i32 {
    drawn - range.clamp(0, 1024)
}

/// The cells tried one after the other, from below; the first that takes the bone meal has it.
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
        // The original's remainder does not mind the sign.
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
