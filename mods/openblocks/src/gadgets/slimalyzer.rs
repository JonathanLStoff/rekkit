//! The slimalyzer (`ItemSlimalyzer`): which chunks light it up.

use std::num::Wrapping;

/// What the game mixes into the world's seed for its slime chunks.
const SALT: i64 = 987_234_911;

/// Whether slimes spawn in the chunk, as the game itself decides it: one chunk in ten.
pub fn is_slime_chunk(seed: i64, [x, z]: [i32; 2]) -> bool {
    let (x, z) = (Wrapping(x), Wrapping(z));
    // Each product is cut to 32 bits before it is added, except the third one's last factor.
    let long = |part: Wrapping<i32>| Wrapping(i64::from(part.0));
    let mixed = Wrapping(seed)
        + long(x * x * Wrapping(4_987_142))
        + long(x * Wrapping(5_947_611))
        + long(z * z) * Wrapping(4_392_871)
        + long(z * Wrapping(389_711));
    first_below_ten(mixed.0 ^ SALT) == 0
}

/// `new Random(seed).nextInt(10)`.
fn first_below_ten(seed: i64) -> i32 {
    const FACTOR: i64 = 0x5_DEEC_E66D;
    const MASK: i64 = (1 << 48) - 1;
    let mut state = (seed ^ FACTOR) & MASK;
    loop {
        state = state.wrapping_mul(FACTOR).wrapping_add(11) & MASK;
        let bits = i32::try_from(state >> 17).unwrap_or(0);
        let value = bits % 10;
        // The last, incomplete ten of the range would make small numbers likelier.
        if (bits - value).checked_add(9).is_some() {
            return value;
        }
    }
}

/// The chunk a holder stands in.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a place outside the world only has to give some chunk"
)]
pub fn chunk([x, _, z]: [f64; 3]) -> [i32; 2] {
    [x, z].map(|at| at.floor() as i32 >> 4)
}

/// Whether the change of a stack's state is heard: only when it lights up.
pub fn signals(was_on: bool, is_on: bool) -> bool {
    is_on && !was_on
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chunks_are_the_games_own() {
        // Counted with Java's own `Random`: slime chunks of four worlds, and how many of the
        // hundred by hundred around the middle.
        let worlds = [
            (0, [-1233, -1257], 1042),
            (42, [-923, -345], 984),
            (-8_011_234_567_891_234, [1_875_000, -1_875_000], 955),
            (i64::MAX, [-303, -1884], 1078),
        ];
        for (seed, slimes, count) in worlds {
            assert!(is_slime_chunk(seed, slimes));
            let near = (0..10_000).map(|i| [i % 100 - 50, i / 100 - 50]);
            assert_eq!(near.filter(|at| is_slime_chunk(seed, *at)).count(), count);
        }
        assert!(!is_slime_chunk(0, [1_875_000, -1_875_000]));
        assert!(is_slime_chunk(0, [-900_001, 1_234_567]));
    }

    #[test]
    fn far_chunks_do_not_overflow() {
        for at in [i32::MIN, i32::MAX, 1_875_000] {
            let _ = is_slime_chunk(i64::MAX, [at, at]);
        }
    }

    #[test]
    fn the_chunk_is_the_one_under_the_holder() {
        assert_eq!(chunk([-0.5, 64.0, 16.0]), [-1, 1]);
        assert_eq!(chunk([15.9, 64.0, -16.1]), [0, -2]);
    }

    #[test]
    fn only_lighting_up_is_heard() {
        assert!(signals(false, true));
        assert!(!signals(true, true) && !signals(true, false) && !signals(false, false));
    }
}
