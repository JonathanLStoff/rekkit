//! The golden eye in a hand (`ItemGoldenEye`): what it learns, and when it may be thrown.

/// The damage of one that is used up.
pub const USED_UP: u32 = 100;
/// The entry of the list it learned, in its data.
pub const STRUCTURE: &str = "Structure";
/// Ticks for which it rests after a search: the game may need long for one.
pub const REST: i32 = 20;
/// How far a search goes, in chunks, as `/locate` does.
pub const RADIUS: i32 = 100;
/// So many entries of the list are looked for in one click.
pub const SEARCHES: usize = 8;
pub const VOLUME: f32 = 0.5;

/// Whether a click with it looks for its structure.
pub fn may_fly(damage: u32, structure: &str) -> bool {
    damage < USED_UP && !structure.is_empty()
}

/// Which of the `found` places is the nearest to `from`; the first one of two as near.
pub fn nearest(from: [f64; 3], found: &[[i32; 3]]) -> Option<usize> {
    let away = |at: &[i32; 3]| -> f64 {
        let ways = at.iter().zip(from);
        ways.map(|(&at, from)| (f64::from(at) - from).powi(2)).sum()
    };
    let distances = found.iter().map(away).enumerate();
    distances
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(index, _)| index)
}

/// The pitch of the throw; `roll` is from 0 to 1.
pub fn pitch(roll: f32) -> f32 {
    0.4 / (roll * 0.4 + 0.8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_flies_until_it_is_used_up_and_only_to_a_structure() {
        assert!(may_fly(0, "minecraft:fortress"));
        assert!(may_fly(99, "#minecraft:village"));
        assert!(!may_fly(100, "#minecraft:village"));
        assert!(!may_fly(101, "#minecraft:village"));
        assert!(!may_fly(0, ""));
    }

    #[test]
    fn it_learns_the_nearest() {
        let from = [100.5, 64.0, -20.0];
        assert_eq!(nearest(from, &[]), None);
        assert_eq!(nearest(from, &[[9000, 0, 0]]), Some(0));
        let found = [[0, 0, 0], [160, 0, -20], [90, 0, -90]];
        assert_eq!(nearest(from, &found), Some(1));
        assert_eq!(nearest([0.0; 3], &[[5, 0, 0], [0, 0, 5]]), Some(0));
    }

    #[test]
    fn the_sound_is_a_bow_shot_low() {
        assert_eq!(pitch(0.0), 0.5);
        assert!((pitch(1.0) - 1.0 / 3.0).abs() < 1e-6);
    }
}
