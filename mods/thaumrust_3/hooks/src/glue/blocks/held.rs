use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;

type Pos = [i32; 3];

#[derive(Debug)]
pub struct Queue<T> {
    places: Vec<(String, Pos, T)>,
}

impl<T> Queue<T> {
    pub const fn new() -> Self {
        Self { places: Vec::new() }
    }

    pub fn push(&mut self, dimension: &str, pos: Pos, what: T) {
        self.places.push((dimension.to_string(), pos, what));
    }

    pub fn push_new(&mut self, dimension: &str, pos: Pos, what: T)
    where
        T: PartialEq,
    {
        if !self.of(dimension).any(|(at, of)| at == pos && *of == what) {
            self.push(dimension, pos, what);
        }
    }

    pub fn of(&self, dimension: &str) -> impl Iterator<Item = (Pos, &T)> {
        let here = self.places.iter().filter(move |(of, ..)| of == dimension);
        here.map(|(_, pos, what)| (*pos, what))
    }

    pub fn all(&self) -> &[(String, Pos, T)] {
        &self.places
    }

    pub fn contains(&self, dimension: &str, pos: Pos) -> bool {
        let mut places = self.places.iter();
        places.any(|(of, at, _)| of == dimension && *at == pos)
    }

    pub fn clear(&mut self) {
        self.places.clear();
    }

    pub fn take(&mut self, dimension: &str, held: impl Fn(Pos) -> bool) -> Vec<(Pos, T)> {
        self.places
            .extract_if(.., |(of, pos, _)| of == dimension && held(*pos))
            .map(|(_, pos, what)| (pos, what))
            .collect()
    }

    pub fn take_where(&mut self, wanted: impl Fn(&T) -> bool) -> Vec<T> {
        let taken = self.places.extract_if(.., |(_, _, what)| wanted(what));
        taken.map(|(_, _, what)| what).collect()
    }

    fn forget(
        &mut self,
        dimension: &str,
        held: impl Fn(Pos) -> bool,
        stands: impl Fn(Pos) -> bool,
    ) {
        self.take(dimension, |pos| held(pos) && !stands(pos));
    }
}

pub fn lock<T>(queue: &Mutex<Queue<T>>) -> MutexGuard<'_, Queue<T>> {
    queue.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn take<T>(host: &dyn ServerHost, level: LevelRef, queue: &Mutex<Queue<T>>) -> Vec<(Pos, T)> {
    lock(queue).take(host.dimension(), |pos| level.is_loaded(host, pos))
}

pub fn forget_without<T>(
    host: &dyn ServerHost,
    level: LevelRef,
    queue: &Mutex<Queue<T>>,
    block: &str,
) {
    let stands = |pos| {
        level
            .block(host, pos)
            .is_some_and(|at| at.id(host) == block)
    };
    let held = |pos| level.is_loaded(host, pos);
    lock(queue).forget(host.dimension(), held, stands);
}

pub fn is_gone(was_gone: bool, holds: Option<bool>) -> bool {
    was_gone || holds.unwrap_or(true)
}

pub fn holds(host: &dyn ServerHost, (level, at): (LevelRef, [f64; 3])) -> bool {
    host.level(host.dimension()) == Some(level)
        && level.is_loaded(host, at.map(|at| at.floor() as i32))
}

pub fn holds_player(host: &dyn ServerHost, player: u128) -> bool {
    let body = host.player(player).map(|player| player.entity());
    body.and_then(|body| body.level(host).zip(body.position(host)))
        .is_some_and(|last| holds(host, last))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn each_part_works_its_own<T>(queue: &Mutex<Queue<T>>, what: impl Fn() -> T) {
        const LEVEL: &str = "test:split";
        let (west, east) = ([-20, 64, 0], [20, 64, 0]);
        lock(queue).push(LEVEL, west, what());
        lock(queue).push(LEVEL, east, what());
        let places = |taken: Vec<(Pos, T)>| taken.into_iter().map(|(at, _)| at).collect::<Vec<_>>();
        let tick = |level, held: fn(Pos) -> bool| places(lock(queue).take(level, held));

        assert!(tick("test:other", |_| true).is_empty());
        assert_eq!(tick(LEVEL, |[x, ..]| x > 0), [east]);
        assert!(tick(LEVEL, |[x, ..]| x > 0).is_empty());
        assert!(lock(queue).contains(LEVEL, west));
        assert_eq!(tick(LEVEL, |[x, ..]| x < 0), [west]);
        assert!(tick(LEVEL, |_| true).is_empty());
    }

    #[test]
    fn the_same_waits_once_for_each_place_and_level() {
        let mut queue = Queue::new();
        for (level, x, what) in [
            ("a", 1, 1),
            ("a", 1, 1),
            ("a", 1, 2),
            ("a", 2, 1),
            ("b", 1, 1),
        ] {
            queue.push_new(level, [x, 0, 0], what);
        }
        let of: Vec<_> = queue.of("a").collect();
        assert_eq!(of, [([1, 0, 0], &1), ([1, 0, 0], &2), ([2, 0, 0], &1)]);
        assert_eq!(queue.of("b").count(), 1);
    }

    #[test]
    fn only_the_part_that_holds_a_place_forgets_it() {
        let mut queue = Queue::new();
        let (stands, broken) = ([20, 64, 0], [21, 64, 0]);
        queue.push("a", stands, ());
        queue.push("a", broken, ());

        queue.forget("a", |[x, ..]| x < 0, |_| false);
        assert_eq!(queue.of("a").count(), 2);
        queue.forget("a", |[x, ..]| x > 0, |pos| pos == stands);
        assert!(queue.contains("a", stands));
        assert!(!queue.contains("a", broken));
    }

    #[test]
    fn only_the_part_that_holds_the_last_place_says_it_is_gone() {
        assert!(!is_gone(false, Some(false)));
        assert!(is_gone(false, Some(true)));

        assert!(is_gone(true, Some(false)));
        assert!(is_gone(false, None));
    }

    #[test]
    fn a_level_in_one_part_works_all_in_order() {
        let mut queue = Queue::new();
        queue.push("a", [40, 0, 0], 1);
        queue.push("b", [0, 0, 0], 2);
        queue.push("a", [-40, 0, 0], 3);
        let all = queue.take("a", |_| true);
        assert_eq!(all, [([40, 0, 0], 1), ([-40, 0, 0], 3)]);
        assert!(queue.contains("b", [0, 0, 0]));
        queue.clear();
        assert!(!queue.contains("b", [0, 0, 0]));
    }
}
