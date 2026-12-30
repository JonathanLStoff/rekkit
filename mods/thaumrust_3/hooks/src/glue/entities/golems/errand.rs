//! What the golems' errands share: notes between the tick and the goals, the walk to a marked block, and the moment
//! a golem stands at a container it used, with the lid open.
//!
//! A golem file keeps a `static` [`Notes`] of its own, as one golem may have two kinds of work. With [`Errand`] in
//! it, its tick asks [`Notes::due`] when to look for work, writes down where to walk, and calls [`Notes::used`]
//! after it used a container; the goals are [`GoTo`] and [`StayAt`].

use super::goals_common::{Trip, Walking};
use super::lid::move_lid;
use crate::glue::config;
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::{Game, bridge, game};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use tc::golems::state::GolemState;
use tc::marker::{Marked, Pos};

/// Ticks between two looks for work.
const LOOK_EVERY: u32 = 5;
/// Ticks a golem stands at a container it used, with the lid open.
pub const AT_CONTAINER_TICKS: u32 = 5;
/// How near it walks to the middle of a block (squared): beside it, or at its corner.
const NEAR_SQ: f64 = 2.5;

/// What one kind of work notes of each golem, by its entity id.
pub struct Notes<N>(Mutex<BTreeMap<u32, N>>);

impl<N: Default> Notes<N> {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// Reads or changes a golem's note. Call nothing of the host in `with`: the lock is held.
    pub fn noted<R>(&self, entity: EntityRef, with: impl FnOnce(&mut N) -> R) -> R {
        let mut notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        with(notes.entry(entity.id()).or_default())
    }

    /// `entity_leave_level`.
    pub fn left(&self, event: &EntityLeaveLevelEvent<'_>) {
        if super::body::kind_of(event.kind).is_some() {
            let mut notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            notes.remove(&event.entity);
        }
    }
}

#[derive(Default)]
pub struct Errand {
    age: u32,
    /// The block to walk to.
    pub target: Option<Pos>,
    /// It has just come there: look at once, before it turns home.
    arrived: bool,
    /// Ticks left at the container it used.
    at_container: u32,
    /// The chest whose lid it opened.
    lid: Option<Pos>,
}

impl Errand {
    /// One tick: the chest whose lid to shut, and whether to look for work now.
    fn step(&mut self) -> (Option<Pos>, bool) {
        self.age = self.age.wrapping_add(1);
        self.at_container = self.at_container.saturating_sub(1);
        if self.at_container > 0 {
            return (None, false);
        }
        let arrived = std::mem::take(&mut self.arrived);
        let due = arrived || self.age.is_multiple_of(LOOK_EVERY);
        (self.lid.take(), due)
    }
}

impl Notes<Errand> {
    /// One tick: shuts the lid once the golem is done at its container. True if it is to look for work now.
    pub fn due(&self, host: &mut dyn ServerHost, entity: EntityRef) -> bool {
        let (shut, due) = self.noted(entity, Errand::step);
        if let Some(chest) = shut
            && let Some(level) = entity.level(host)
        {
            move_lid(host, level, entity, chest, false);
        }
        due
    }

    /// It stands at the container a moment, with the lid open.
    pub fn used(&self, host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, pos: Pos) {
        let opens = config::current(host.config_files()).golem_chest_interact
            && move_lid(host, level, entity, pos, true);
        self.noted(entity, |note| {
            note.at_container = AT_CONTAINER_TICKS;
            note.lid = opens.then_some(pos);
        });
    }
}

/// Alive, not stopped by its open screen, and on no way.
pub fn stands_still(host: &dyn Host, entity: EntityRef) -> bool {
    host.mob(entity).is_some_and(|mob| {
        entity.is_alive(host) == Some(true)
            && mob.ai_paused(host) != Some(true)
            && mob.is_done(host) == Some(true)
    })
}

pub fn home_container(golem: &GolemState) -> Pos {
    let at = golem.home_container();
    [at.0, at.1, at.2]
}

/// `count` of a stack, None for none.
pub fn left_over(stack: CoreStack, count: u32) -> Option<CoreStack> {
    (count > 0).then_some(CoreStack { count, ..stack })
}

/// The slots of a marked container, by their number, with only what can be taken out through the marked side: a
/// furnace shows its fuel from below, but gives only what it made. Empty when it is not loaded.
pub fn takeable(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: Marked,
) -> Vec<Option<CoreStack>> {
    if !level.is_loaded(host, from.pos) {
        return Vec::new();
    }
    let side = game::face(from.side);
    let slots = Game::at(host, level).native_container_slots(from.pos, side);
    let shown = slots
        .unwrap_or_default()
        .iter()
        .map(|view| view.stack.as_ref().map(bridge::stack))
        .collect();
    given(shown, |slot| gives(host, level, from.pos, side, slot))
}

/// Leaves out the stacks in slots that give nothing. The others keep their numbers.
pub fn given(
    mut slots: Vec<Option<CoreStack>>,
    mut gives: impl FnMut(usize) -> bool,
) -> Vec<Option<CoreStack>> {
    for (slot, stack) in slots.iter_mut().enumerate() {
        if stack.is_some() && !gives(slot) {
            *stack = None;
        }
    }
    slots
}

/// Whether an item comes out of the slot: taken out, then put back.
fn gives(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    side: Direction,
    slot: usize,
) -> bool {
    let Some(items) = level.capability(host, &ITEMS, pos, Some(side)) else {
        return false;
    };
    let Some(resource) = items.resource(host, slot) else {
        return false;
    };
    let mut comes = false;
    let _ = host.transaction(|host, tx| {
        comes = items.extract(host, tx, slot, &resource, 1) > 0;
        Err::<(), _>(())
    });
    comes
}

/// Keeps a golem at the container it has just used.
pub struct StayAt {
    pub notes: &'static Notes<Errand>,
    pub name: &'static str,
}

impl Goal for StayAt {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.notes
            .noted(cx.mob().entity(), |note| note.at_container > 0)
    }

    fn name(&self) -> &'static str {
        self.name
    }
}

/// Walks to the block the tick chose. The tick does the work as soon as the walk is over: in the original the
/// tasks that take and put come before the walk home, and may start once the golem has no path.
pub struct GoTo {
    notes: &'static Notes<Errand>,
    name: &'static str,
    target: Option<Pos>,
    trip: Trip,
}

impl GoTo {
    pub fn new(notes: &'static Notes<Errand>, name: &'static str) -> Self {
        Self {
            notes,
            name,
            target: None,
            trip: Trip::default(),
        }
    }

    fn chosen(&self, cx: &GoalContext<'_>) -> Option<Pos> {
        self.notes.noted(cx.mob().entity(), |note| note.target)
    }
}

impl Goal for GoTo {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.chosen(cx).is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let target = self.chosen(cx);
        target.is_some() && target == self.target && self.trip.goes_on()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.trip = Trip::default();
        self.target = self.chosen(cx);
        if let Some(target) = self.target {
            let to = target.map(|v| f64::from(v) + 0.5);
            self.trip = Trip::begin(cx, to, NEAR_SQ);
        }
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if self.trip.step(cx) == Some(Walking::Arrived) {
            self.notes
                .noted(cx.mob().entity(), |note| note.arrived = true);
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        // The next look chooses anew, unless one already has.
        self.notes.noted(cx.mob().entity(), |note| {
            if note.target == self.target {
                note.target = None;
            }
        });
        self.target = None;
        self.trip = Trip::default();
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks until the next look.
    fn wait(note: &mut Errand) -> usize {
        1 + std::iter::from_fn(|| (!note.step().1).then_some(())).count()
    }

    #[test]
    fn it_looks_every_fifth_tick_and_at_once_when_it_has_arrived() {
        let mut note = Errand::default();
        assert_eq!([wait(&mut note), wait(&mut note)], [5, 5]);
        note.arrived = true;
        assert_eq!([wait(&mut note), wait(&mut note)], [1, 4]);
    }

    #[test]
    fn a_stack_that_does_not_come_out_is_left_out_and_the_others_keep_their_slots() {
        let coal = Some(CoreStack::new("minecraft:coal", 8));
        let iron = Some(CoreStack::new("minecraft:iron_ingot", 3));
        let shown = vec![coal, None, iron.clone()];
        let mut asked = Vec::new();
        let given = given(shown, |slot| {
            asked.push(slot);
            slot == 2
        });
        assert_eq!(given, [None, None, iron]);
        assert_eq!(asked, [0, 2]);
    }

    #[test]
    fn it_looks_only_when_the_lid_is_shut_again() {
        let chest = [1, 2, 3];
        let mut note = Errand {
            at_container: 3,
            lid: Some(chest),
            arrived: true,
            ..Errand::default()
        };
        assert_eq!(note.step(), (None, false));
        assert_eq!(note.step(), (None, false));
        assert_eq!(note.step(), (Some(chest), true));
        assert_eq!(note.step(), (None, false));
    }
}
