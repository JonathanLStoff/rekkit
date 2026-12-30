//! The mapping job of the cartographer (`EntityCartographer.MapJobs`): when the next chunk is due,
//! and how many there are along a side of its map.
//!
//! The jobs themselves are not kept: they are the chunks of the record whose bit is clear, so that
//! there is nothing to be missing when a map is taken, saved or loaded.

use super::builder::Bits;

/// Ticks between two chunks.
const DELAY: i32 = 5;

/// Never saved, as in the original: a cartographer that was loaded waits anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown(i32);

impl Default for Countdown {
    fn default() -> Self {
        Self(DELAY)
    }
}

impl Countdown {
    /// One tick; true when a chunk is due. It stands still unless the cartographer `works`: it has
    /// a map and is in the dimension of it.
    pub fn tick(&mut self, works: bool) -> bool {
        if !works {
            return false;
        }
        let is_due = self.0 <= 0;
        self.0 = if is_due { DELAY } else { self.0 - 1 };
        is_due
    }
}

/// The chunks along a side of the map these bits belong to, 0 without a map.
pub fn side(done: &Bits) -> usize {
    (done.bytes().len() * 8).isqrt()
}

#[cfg(test)]
mod tests {
    use super::super::builder::{draw_chunk, jobs, next_job, Column};
    use super::super::record::{Record, GROUND};
    use super::*;

    #[test]
    fn a_chunk_is_due_every_sixth_tick() {
        let mut countdown = Countdown::default();
        let due: Vec<_> = (1..=18).filter(|_| countdown.tick(true)).collect();
        assert_eq!(due, [6, 12, 18]);
    }

    #[test]
    fn it_waits_where_it_does_not_work() {
        let mut countdown = Countdown::default();
        assert!((0..4).all(|_| !countdown.tick(true)));
        assert!((0..100).all(|_| !countdown.tick(false)));
        assert!(!countdown.tick(true));
        assert!(countdown.tick(true));
    }

    #[test]
    fn the_side_of_every_scale() {
        for (scale, chunks) in [(0, 4), (1, 8), (2, 16), (3, 32), (4, 64)] {
            assert_eq!(side(&Bits::new(scale)), chunks);
        }
        assert_eq!(side(&Bits::default()), 0);
    }

    /// Works for some ticks, with the chunks `loaded`; gives how many it drew.
    fn work(
        record: &mut Record,
        done: &mut Bits,
        ticks: usize,
        loaded: fn([i32; 2]) -> bool,
    ) -> usize {
        let mut countdown = Countdown::default();
        let mut drawn = 0;
        for _ in 0..ticks {
            if !countdown.tick(true) {
                continue;
            }
            if let Some(job) = next_job(jobs(record, done), [0, 0], loaded) {
                draw_chunk(record, &job, |_, _| Column {
                    ground: Some((64, 1)),
                    liquid: None,
                });
                done.set(job.bit);
                drawn += 1;
            }
        }
        drawn
    }

    fn begun() -> (Record, Bits) {
        let mut record = Record::new(0);
        record.reset("minecraft:overworld", 0, 0);
        (record, Bits::new(0))
    }

    #[test]
    fn the_smallest_map_takes_96_ticks_and_then_nothing_is_left() {
        let (mut record, mut done) = begun();
        assert_eq!(work(&mut record, &mut done, 95, |_| true), 15);
        let (mut record, mut done) = begun();
        assert_eq!(work(&mut record, &mut done, 96, |_| true), 16);
        assert!(record.layers[GROUND]
            .colours
            .iter()
            .all(|colour| *colour == 1));
        assert_eq!(work(&mut record, &mut done, 600, |_| true), 0);
    }

    #[test]
    fn it_goes_on_with_what_was_not_loaded() {
        let (mut record, mut done) = begun();
        assert_eq!(work(&mut record, &mut done, 600, |[x, _]| x < 0), 8);
        // Saved and read, as by a chunk that unloads.
        let mut done = Bits::from_bytes(done.bytes().to_vec());
        done.fit(record.scale);
        assert_eq!(work(&mut record, &mut done, 600, |_| true), 8);
        assert!(jobs(&record, &done).is_empty());
    }

    #[test]
    fn a_map_that_was_taken_begins_anew() {
        let (mut record, mut done) = begun();
        work(&mut record, &mut done, 60, |_| true);
        let kept = record.clone();
        done = Bits::default();
        assert_eq!((side(&done), &record), (0, &kept));
        done.fit(record.scale);
        assert_eq!(jobs(&record, &done).len(), 16);
    }
}
