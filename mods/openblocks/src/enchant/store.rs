//! What a player has besides the luck itself, which alone is saved: when a prank is looked for
//! (`FlimFlamEnchantmentsHandler.canFlimFlam`).

use super::luck::probability;

/// Better luck brings no pranks.
const LUCKY: i32 = 30;
/// The ticks from one look to the next.
const PAUSE: i32 = 300;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timer {
    cooldown: i32,
    /// A hit asks for a prank in the next tick.
    pub force_next: bool,
}

impl Timer {
    /// One tick: how probable a prank is in it, 0 to 1.
    pub fn tick(&mut self, luck: i32) -> f64 {
        if std::mem::take(&mut self.force_next) {
            self.cooldown = PAUSE;
            return 1.0;
        }
        if luck > LUCKY {
            return 0.0;
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return 0.0;
        }
        self.cooldown = PAUSE;
        probability(luck)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks, from 0, in which there may be a prank.
    fn looks(timer: &mut Timer, luck: i32, ticks: usize) -> Vec<usize> {
        (0..ticks).filter(|_| timer.tick(luck) > 0.0).collect()
    }

    #[test]
    fn it_looks_every_301_ticks() {
        assert_eq!(looks(&mut Timer::default(), -1000, 910), [0, 301, 602, 903]);
        assert_eq!(looks(&mut Timer::default(), 30, 310), [0, 301]);
    }

    #[test]
    fn it_waits_while_the_luck_is_good() {
        let mut timer = Timer::default();
        assert_eq!(looks(&mut timer, 31, 1000), []);
        assert_eq!(looks(&mut timer, 30, 101), [0]);
        assert_eq!(looks(&mut timer, 31, 1000), []);
        assert_eq!(looks(&mut timer, 30, 201), [200]);
    }

    #[test]
    fn a_forced_one_comes_at_once_and_the_pause_after_it() {
        let mut timer = Timer::default();
        looks(&mut timer, -100, 10);
        timer.force_next = true;
        assert_eq!(timer.tick(1000), 1.0);
        assert!(!timer.force_next);
        assert_eq!(looks(&mut timer, -100, 310), [300]);
    }
}
