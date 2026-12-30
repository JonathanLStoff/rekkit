//! What went with block entities that were taken away, until the end of a level's tick makes something of it.
//!
//! `block_changed_by` hears of every removal, also by `/setblock` and `/fill`, which skip
//! `pre_remove_side_effects`. But only the latter can save, so it notes the same with the level, in case the server
//! stops before the next tick.
//!
//! The engine can split a level into regions, which have none of the level's saved data. So the list here is what
//! counts, for all parts, and the saved one is a copy that is read once, when the level opened. The server's own
//! part alone keeps it.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;

use super::held::Queue;
use crate::glue::aura;

type Pos = [i32; 3];
type Places<T> = Vec<(Pos, T)>;

/// The copy that is saved with the level.
pub type Saved<T> = AttachmentType<Vec<(Pos, T)>>;

struct State<T> {
    queue: Queue<T>,
    /// The levels whose saved copy is in the queue.
    read: Vec<String>,
}

/// Each with its dimension and place, until the part of the level that holds the place ticks.
pub struct Removed<T>(Mutex<State<T>>);

impl<T: Clone + PartialEq + Send + Sync + 'static> Removed<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(State {
            queue: Queue::new(),
            read: Vec::new(),
        }))
    }

    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `block_changed_by`: notes what `read` finds in the saved data, if a `block` went.
    pub fn changed(
        &self,
        level: &dyn LevelHost,
        event: &BlockChangedByEvent<'_>,
        block: &str,
        read: impl FnOnce(&Compound) -> Option<T>,
    ) {
        if event.old.block() == event.new.block() || level.state_block(event.old) != Some(block) {
            return;
        }
        if let Some(what) = event.old_block_entity.as_ref().and_then(read) {
            let BlockPos { x, y, z } = event.pos;
            let dimension = event.dimension.key().id();
            self.state().queue.push(dimension, [x, y, z], what);
        }
    }

    /// Adds one for a place in any level.
    pub fn push(&self, dimension: &str, pos: Pos, what: T) {
        self.state().queue.push(dimension, pos, what);
    }

    /// The same, unless it already waits there.
    pub fn push_new(&self, dimension: &str, pos: Pos, what: T) {
        self.state().queue.push_new(dimension, pos, what);
    }

    /// All that waits, with the level and place of each.
    pub fn all(&self) -> Vec<(String, Pos, T)> {
        self.state().queue.all().to_vec()
    }

    /// Takes those of a level whose place is `held`, for a list that is not saved with the levels.
    pub fn take_held(&self, dimension: &str, held: impl Fn(Pos) -> bool) -> Vec<(Pos, T)> {
        self.state().queue.take(dimension, held)
    }

    /// Queues what the host's level saved, and removes that copy: the list is saved elsewhere now.
    pub fn take_over<S>(&self, level: &mut S, dimension: &str, saved: &Saved<T>)
    where
        S: AttachmentStore + ?Sized,
    {
        let known = copy(level, saved);
        if known.is_empty() {
            return;
        }
        for (pos, what) in known {
            self.push_new(dimension, pos, what);
        }
        write(level, saved, Vec::new());
    }

    /// The places in a level where one waits that is `wanted`.
    pub fn places(&self, dimension: &str, wanted: impl Fn(&T) -> bool) -> Vec<Pos> {
        let state = self.state();
        let here = state.queue.of(dimension);
        here.filter(|(_, what)| wanted(what))
            .map(|(pos, _)| pos)
            .collect()
    }

    /// Takes those of all levels that are `wanted`. The saved copies follow in the ticks of their levels.
    pub fn take_where(&self, wanted: impl Fn(&T) -> bool) -> Vec<T> {
        self.state().queue.take_where(wanted)
    }

    /// `level_load`: what the level saved has to be read.
    pub fn level_opened(&self, dimension: &str) {
        self.state().read.retain(|read| read != dimension);
    }

    /// `level_tick_post` on a server: takes what went in the chunks this part holds.
    pub fn ready(&self, host: &mut dyn ServerHost, saved: &Saved<T>) -> Vec<(Pos, T)> {
        let dimension = host.dimension();
        let Some(level) = host.level(dimension) else {
            return Vec::new();
        };
        let known = copy(host, saved);
        let keeps = aura::keeps_level(host);
        let held = |pos| level.is_loaded(&*host, pos);
        let (ready, left) = self.part(dimension, keeps.then_some(&known), held);
        if left != known {
            write(host, saved, left);
        }
        ready
    }

    /// What this part takes, and what it has to save: nothing without the `known` copy, which only the part that
    /// keeps the level has.
    fn part(
        &self,
        dimension: &str,
        known: Option<&Vec<(Pos, T)>>,
        held: impl Fn(Pos) -> bool,
    ) -> (Places<T>, Places<T>) {
        let mut state = self.state();
        if let Some(known) = known
            && !state.read.iter().any(|read| read == dimension)
        {
            state.read.push(dimension.to_string());
            for (pos, what) in known {
                state.queue.push_new(dimension, *pos, what.clone());
            }
        }
        let ready = state.queue.take(dimension, held);
        let left = match known {
            Some(_) => {
                let left = state.queue.of(dimension);
                left.map(|(pos, what)| (pos, what.clone())).collect()
            }
            None => Vec::new(),
        };
        (ready, left)
    }

    /// `server_stopped`.
    pub fn clear(&self) {
        let mut state = self.state();
        state.queue.clear();
        state.read.clear();
    }
}

fn copy<T, S>(level: &mut S, saved: &Saved<T>) -> Vec<(Pos, T)>
where
    T: Clone + Send + Sync + 'static,
    S: AttachmentStore + ?Sized,
{
    let known = saved.get_existing(level, Holder::Level).ok().flatten();
    known.unwrap_or_default()
}

fn write<T, S>(level: &mut S, saved: &Saved<T>, left: Vec<(Pos, T)>)
where
    T: Clone + Send + Sync + 'static,
    S: AttachmentStore + ?Sized,
{
    let written = if left.is_empty() {
        saved.remove(level, Holder::Level).map(|_| ())
    } else {
        saved.set(level, Holder::Level, left)
    };
    if let Err(error) = written {
        log::error!("the {} were not saved: {error:?}", saved.name);
    }
}

/// `pre_remove_side_effects`: saves it with the level until the next tick.
pub fn save<T, S>(level: &mut S, saved: &Saved<T>, pos: Pos, what: T)
where
    T: Clone + Send + Sync + 'static,
    S: AttachmentStore + ?Sized,
{
    let mut all = copy(level, saved);
    all.push((pos, what));
    write(level, saved, all);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const LEVEL: &str = "test:split";
    const WEST: Pos = [-20, 64, 0];
    const EAST: Pos = [20, 64, 0];

    /// Saves two, which a server started anew reads once; the part that keeps the level holds only the first.
    pub fn saved_until_its_part_ticks<T>(saved: &Saved<T>, west: T, east: T)
    where
        T: Clone + PartialEq + std::fmt::Debug + Send + Sync + 'static,
    {
        let mut level = Attachments::default();
        save(&mut level, saved, WEST, west.clone());
        save(&mut level, saved, EAST, east.clone());

        let mut level = Attachments::from_nbt(level.to_nbt());
        let removed = Removed::new();
        let known = copy(&mut level, saved);
        assert_eq!(known, [(WEST, west.clone()), (EAST, east.clone())]);
        let (ready, left) = removed.part(LEVEL, Some(&known), |[x, ..]| x < 0);
        assert_eq!(ready, [(WEST, west)]);
        assert_eq!(left, [(EAST, east.clone())]);
        write(&mut level, saved, left);

        // The region with the other; then the saved copy, which is not read again, goes too.
        let (ready, left) = removed.part(LEVEL, None, |[x, ..]| x > 0);
        assert_eq!(ready, [(EAST, east.clone())]);
        assert!(left.is_empty());
        let known = copy(&mut level, saved);
        assert_eq!(known, [(EAST, east)]);
        let (ready, left) = removed.part(LEVEL, Some(&known), |_| true);
        assert!(ready.is_empty() && left.is_empty());
        write(&mut level, saved, left);
        assert!(copy(&mut level, saved).is_empty());
    }

    #[test]
    fn what_both_hooks_heard_of_is_given_once() {
        let removed = Removed::new();
        removed.state().queue.push(LEVEL, WEST, 'x');
        let (ready, _) = removed.part(LEVEL, Some(&vec![(WEST, 'x')]), |_| true);
        assert_eq!(ready, [(WEST, 'x')]);
        // The same place twice in a tick, with the saved copies that are no longer read.
        removed.state().queue.push(LEVEL, WEST, 'y');
        removed.state().queue.push(LEVEL, WEST, 'y');
        let copies = vec![(WEST, 'y'), (WEST, 'y')];
        let (ready, _) = removed.part(LEVEL, Some(&copies), |_| true);
        assert_eq!(ready, copies);
        assert!(removed.part(LEVEL, Some(&copies), |_| true).0.is_empty());
    }
}
