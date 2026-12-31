//! Following the owner, as the game's own task of the original's time does
//! (`EntityAIFollowOwner(this, 0.7, 10, 2)`).

/// The path speed, times the mob's own speed of 0.7.
pub const SPEED: f64 = 0.7;
const START_SQUARED: f64 = 10.0 * 10.0;
const STOP_SQUARED: f64 = 2.0 * 2.0;
/// From here on it jumps to the owner when it finds no way.
const JUMP_SQUARED: f64 = 12.0 * 12.0;
/// Ticks between two searches for a way.
const AGAIN: i32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Follow {
    /// Ticks until it searches again; none while it does not follow.
    next: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// Find a way to the owner.
    Search,
    /// Drop the path: it is there, or it cannot go on.
    Stop,
}

impl Follow {
    /// Whether it follows now. As long as it does, water is a way like any other: the original's
    /// task switches `setAvoidsWater` off when it starts and back when it stops.
    pub fn follows(self) -> bool {
        self.next.is_some()
    }

    /// One tick. `owner` is the squared distance to the owner, none without one; `idle` tells that
    /// it has no path; tasks start only on a tick that `may_start`.
    pub fn tick(&mut self, owner: Option<f64>, idle: bool, may_start: bool) -> Step {
        match self.next {
            Some(_) if idle || owner.is_none_or(|far| far <= STOP_SQUARED) => {
                self.next = None;
                return Step::Stop;
            }
            Some(_) => {}
            None if may_start && owner.is_some_and(|far| far >= START_SQUARED) => {
                self.next = Some(0);
            }
            None => return Step::Nothing,
        }
        let next = self.next.unwrap_or(0) - 1;
        if next > 0 {
            self.next = Some(next);
            return Step::Nothing;
        }
        self.next = Some(AGAIN);
        Step::Search
    }
}

/// Whether one that found no way jumps to its owner.
pub fn jumps(owner: f64, tied: bool) -> bool {
    !tied && owner >= JUMP_SQUARED
}

/// Whether a way that was searched from `from` and is at its end at `at` led nowhere. The original's
/// search gave none then; the game's own gives one that ends where it begins.
pub fn led_nowhere(from: Option<[f64; 3]>, at: [f64; 3]) -> bool {
    from.is_some_and(|from| from.map(f64::floor) == at.map(f64::floor))
}

/// The places it may jump to, in the order it tries them: the rim of the 5 x 5 blocks around the
/// owner, at the height of the owner's feet.
pub fn places(owner: [f64; 3]) -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = owner.map(|c| c.floor() as i32);
    (0..=4)
        .flat_map(|i| (0..=4).map(move |j| (i, j)))
        .filter(|(i, j)| !((1..=3).contains(i) && (1..=3).contains(j)))
        .map(move |(i, j)| [x - 2 + i, y, z - 2 + j])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_ten_blocks_and_stops_at_two() {
        let mut task = Follow::default();
        assert_eq!(task.tick(Some(99.0), true, true), Step::Nothing);
        assert_eq!(task.tick(Some(100.0), true, false), Step::Nothing);
        assert_eq!(task.tick(Some(100.0), true, true), Step::Search);
        assert_eq!(task.tick(Some(50.0), false, true), Step::Nothing);
        assert_eq!(task.tick(Some(4.0), false, true), Step::Stop);
        assert_eq!(task.tick(Some(50.0), true, true), Step::Nothing);
    }

    #[test]
    fn swims_from_the_tick_it_starts_to_the_one_it_stops() {
        let mut task = Follow::default();
        task.tick(Some(99.0), true, true);
        assert!(!task.follows());
        assert_eq!(task.tick(Some(100.0), true, true), Step::Search);
        assert!(task.follows());
        task.tick(Some(50.0), false, true);
        assert!(task.follows());
        assert_eq!(task.tick(Some(4.0), false, true), Step::Stop);
        assert!(!task.follows());
    }

    #[test]
    fn searches_every_ten_ticks() {
        let mut task = Follow::default();
        let found = (0..31).filter(|_| task.tick(Some(200.0), false, true) == Step::Search);
        assert_eq!(found.count(), 4);
    }

    #[test]
    fn gives_up_without_a_path_or_an_owner() {
        for (owner, idle) in [(Some(200.0), true), (None, false)] {
            let mut task = Follow::default();
            task.tick(Some(200.0), true, true);
            assert_eq!(task.tick(owner, idle, true), Step::Stop);
            assert_eq!(task, Follow::default());
        }
    }

    #[test]
    fn a_way_that_ends_in_its_first_block_is_none() {
        let at = [0.4, 64.0, -0.5];
        assert!(led_nowhere(Some([0.9, 64.0, -0.1]), at));
        assert!(!led_nowhere(Some([0.9, 64.0, 0.1]), at));
        assert!(!led_nowhere(None, at));
    }

    #[test]
    fn jumps_to_the_rim_from_twelve_blocks() {
        assert!(jumps(144.0, false) && !jumps(143.0, false) && !jumps(400.0, true));
        let places: Vec<_> = places([0.5, 64.0, -0.5]).collect();
        assert_eq!(places.len(), 16);
        assert_eq!(places[0], [-2, 64, -3]);
        assert!(!places.contains(&[0, 64, -1]));
    }
}
