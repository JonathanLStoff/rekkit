//! Places that world generation noted and a level's tick finishes once their chunks are loaded.
//!
//! The engine can split a level into regions: the tick then runs once for each part, and each holds only its own
//! chunks. So the list is here, for all parts, and a place stays on it until the part that holds it comes. Only
//! the server's own part has the saved data of the level, and it alone saves the list.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;

use crate::glue::aura;

type Pos = [i32; 3];

/// The unfinished places of every level.
#[derive(Debug, Default)]
pub struct Waiting {
    places: Vec<(String, Pos)>,
    /// The levels whose saved places are on the list.
    read: Vec<String>,
}

impl Waiting {
    pub const fn new() -> Self {
        Self {
            places: Vec::new(),
            read: Vec::new(),
        }
    }

    /// Notes a place, once however often it is told.
    pub fn push(&mut self, dimension: &str, pos: Pos) {
        if !self.of(dimension).contains(&pos) {
            self.places.push((dimension.to_string(), pos));
        }
    }

    /// The level opened: what it saved has to be read.
    pub fn level_opened(&mut self, dimension: &str) {
        self.read.retain(|read| read != dimension);
    }

    /// Adds what the level saved, the first time after it opened.
    fn add_saved(&mut self, dimension: &str, saved: &[Pos]) {
        if self.read.iter().any(|read| read == dimension) {
            return;
        }
        self.read.push(dimension.to_string());
        for pos in saved {
            self.push(dimension, *pos);
        }
    }

    /// Takes the places of a level that are `here`; the others stay.
    fn take(&mut self, dimension: &str, here: impl Fn(Pos) -> bool) -> Vec<Pos> {
        self.places
            .extract_if(.., |(at, pos)| at == dimension && here(*pos))
            .map(|(_, pos)| pos)
            .collect()
    }

    fn of(&self, dimension: &str) -> Vec<Pos> {
        let places = self.places.iter().filter(|(at, _)| at == dimension);
        places.map(|(_, pos)| *pos).collect()
    }
}

pub fn lock(waiting: &Mutex<Waiting>) -> MutexGuard<'_, Waiting> {
    waiting.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `level_tick_post` on a server: takes the places that are `here`, and saves the others with the level.
pub fn ready(
    host: &mut dyn ServerHost,
    waiting: &Mutex<Waiting>,
    saved: &AttachmentType<Vec<Pos>>,
    here: impl Fn(&dyn ServerHost, LevelRef, Pos) -> bool,
) -> Vec<Pos> {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return Vec::new();
    };
    let before = aura::keeps_level(host).then(|| {
        let known = saved.get_existing(host, Holder::Level).ok().flatten();
        known.unwrap_or_default()
    });
    if let Some(before) = &before {
        lock(waiting).add_saved(dimension, before);
    }
    let ready = lock(waiting).take(dimension, |pos| here(&*host, level, pos));
    let left = lock(waiting).of(dimension);
    if before.is_some_and(|before| before != left) {
        let kept = if left.is_empty() {
            saved.remove(host, Holder::Level).map(|_| ())
        } else {
            saved.set(host, Holder::Level, left).map(|_| ())
        };
        if let Err(error) = kept {
            log::error!("the unfinished {} were not saved: {error:?}", saved.name);
        }
    }
    ready
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    #[test]
    fn a_place_waits_for_the_part_of_its_level_that_holds_it() {
        let mut waiting = Waiting::new();
        let (west, east) = ([-20, 64, 0], [20, 64, 0]);
        for pos in [west, east, west] {
            waiting.push(OVERWORLD, pos);
        }
        assert!(waiting.take(NETHER, |_| true).is_empty());
        assert_eq!(waiting.take(OVERWORLD, |[x, ..]| x > 0), [east]);
        assert!(waiting.take(OVERWORLD, |[x, ..]| x > 0).is_empty());
        assert_eq!(waiting.of(OVERWORLD), [west]);
        assert_eq!(waiting.take(OVERWORLD, |[x, ..]| x < 0), [west]);
        assert!(waiting.of(OVERWORLD).is_empty());
    }

    #[test]
    fn saved_places_are_read_once_for_each_opening() {
        let mut waiting = Waiting::new();
        let (a, b) = ([1, 2, 3], [4, 5, 6]);
        waiting.push(OVERWORLD, b);
        waiting.add_saved(OVERWORLD, &[a, b]);
        assert_eq!(waiting.of(OVERWORLD), [b, a]);
        // Another part finished one; what the level still has saved does not bring it back.
        assert_eq!(waiting.take(OVERWORLD, |pos| pos == a), [a]);
        waiting.add_saved(OVERWORLD, &[a, b]);
        assert_eq!(waiting.of(OVERWORLD), [b]);
        waiting.level_opened(OVERWORLD);
        waiting.add_saved(OVERWORLD, &[a]);
        assert_eq!(waiting.of(OVERWORLD), [b, a]);
    }
}
