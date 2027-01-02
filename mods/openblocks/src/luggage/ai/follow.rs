pub const SPEED: f64 = 0.7;
const START_SQUARED: f64 = 10.0 * 10.0;
const STOP_SQUARED: f64 = 2.0 * 2.0;
const JUMP_SQUARED: f64 = 12.0 * 12.0;
const AGAIN: i32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Follow {
    next: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    Search,
    Stop,
}

impl Follow {
    pub fn follows(self) -> bool {
        self.next.is_some()
    }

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

pub fn jumps(owner: f64, tied: bool) -> bool {
    !tied && owner >= JUMP_SQUARED
}

pub fn led_nowhere(from: Option<[f64; 3]>, at: [f64; 3]) -> bool {
    from.is_some_and(|from| from.map(f64::floor) == at.map(f64::floor))
}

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
