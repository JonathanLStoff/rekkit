//! The spray of XP juice under a shower that pours (`TileEntityXPShower.trySpawnParticles`).

/// The ticks it goes on after the last orbs.
const LASTS: i64 = 10;

/// Whether a client adds a drop at `now`. `last` is when orbs came last, `setting` the player's
/// particle option: 0 all, 1 fewer, 2 as few as can be.
pub fn sprays(now: i64, last: i64, setting: u8) -> bool {
    if !(0..=LASTS).contains(&(now - last)) {
        return false;
    }
    match setting {
        0 => true,
        // The original shows one in three. The engine leaves a third of these out by itself.
        1 => now.rem_euclid(2) == 0,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_on_for_ten_ticks() {
        assert!(sprays(100, 100, 0) && sprays(110, 100, 0));
        assert!(!sprays(111, 100, 0) && !sprays(99, 100, 0));
    }

    #[test]
    fn follows_the_particle_option() {
        assert_eq!((100..110).filter(|&t| sprays(t, 100, 1)).count(), 5);
        assert!(!sprays(100, 100, 2));
    }
}
