//! The wood golem's work: it fetches dropped items and puts them in its home container.
//!
//! For another golem that brings its load home: call [`put_home`] every tick from your `EntityPart`, and add the
//! goal [`AtContainer`] before its other work.
//!
//! Taking and putting change the world, which a goal cannot, so the tick does both, whenever the golem stands
//! still. The goals only walk, or keep it standing.

use super::body;
use super::errand::{AT_CONTAINER_TICKS, Notes, home_container, left_over, stands_still};
use super::goals_common::Trip;
use super::lid::move_lid;
use crate::glue::config;
use crate::glue::entities::special_items;
use crate::glue::lying_item;
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::{Game, bridge, game};
use tc::golems::state::{GolemKind, GolemState};
use tc::golems::supply::picks_up;

/// Closer than this to the middle of its home block (squared), a golem reaches its container.
const HOME_REACH_SQ: f64 = 5.0;
/// How far around its box a golem picks up.
const REACH: f64 = 1.5;
/// How near it walks to an item (squared).
const NEAR_SQ: f64 = 1.0;
/// It takes nothing dropped so lately that this many ticks of its pickup delay are left.
const TOO_FRESH: i32 = 5;
const LOOK_FOR_ITEMS: u32 = 3;
/// The original counts an item's place from the middle of its box, the engine from the bottom.
const ITEM_MIDDLE: f64 = 0.125;

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(&body::entity_id(GolemKind::Wood), Gatherer);
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    NOTES.left(event);
}

// Between the tick and the goals.

#[derive(Clone, Copy, Debug, PartialEq)]
struct Target {
    entity: u32,
    at: [f64; 3],
}

#[derive(Clone, Default)]
struct Note {
    age: u32,
    target: Option<Target>,
    /// Ticks left at the container.
    at_container: u32,
    /// The chest whose lid it opened.
    lid: Option<[i32; 3]>,
}

static NOTES: Notes<Note> = Notes::new();

// Bringing home.

/// One tick of bringing home: a golem that stands still near home puts what it carries in its container, as much
/// as goes in. True if it put something in.
pub fn put_home(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(level) = entity.level(host) else {
        return false;
    };
    let shut = NOTES.noted(entity, |note| {
        note.at_container = note.at_container.saturating_sub(1);
        if note.at_container == 0 {
            note.lid.take()
        } else {
            None
        }
    });
    if let Some(chest) = shut {
        move_lid(host, level, entity, chest, false);
    }
    if !stands_still(host, entity) {
        return false;
    }
    let (Some(golem), Some(at)) = (body::state(host, entity), entity.position(host)) else {
        return false;
    };
    let Some(carried) = golem.carried.as_ref().filter(|_| near_home(&golem, at)) else {
        return false;
    };
    let pos = home_container(&golem);
    if !level.is_loaded(host, pos) {
        return false;
    }
    let side = game::face(golem.home_facing);
    let rest = Game::at(host, level)
        .native_insert_item(pos, side, bridge::engine_stack(carried))
        .map_or(0, |rest| rest.count);
    if rest >= carried.count {
        return false;
    }
    body::update(host, entity, |golem| {
        golem.carried = golem.carried.take().and_then(|held| left_over(held, rest));
    });
    let already = NOTES.noted(entity, |note| {
        note.at_container = AT_CONTAINER_TICKS;
        note.lid.is_some()
    });
    if !already
        && config::current(host.config_files()).golem_chest_interact
        && move_lid(host, level, entity, pos, true)
    {
        NOTES.noted(entity, |note| note.lid = Some(pos));
    }
    true
}

fn near_home(golem: &GolemState, at: [f64; 3]) -> bool {
    distance_sq(at, home_middle(golem)) <= HOME_REACH_SQ
}

/// Keeps a golem at the container it has just put something in.
pub struct AtContainer;

impl Goal for AtContainer {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        NOTES.noted(cx.mob().entity(), |note| note.at_container > 0)
    }

    fn name(&self) -> &'static str {
        "golem_at_container"
    }
}

// Gathering.

struct Gatherer;

#[mod_api::horizon_part]
impl EntityPart for Gatherer {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(1, AtContainer);
        goals.add_goal(3, Fetch::default());
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let changed = put_home(host, entity) || pick_up(host, entity);
    let due = NOTES.noted(entity, |note| {
        note.age = note.age.wrapping_add(1);
        note.age.is_multiple_of(LOOK_FOR_ITEMS)
    });
    if changed || due {
        let target = find(host, entity);
        NOTES.noted(entity, |note| note.target = target);
    }
}

/// The stack an entity is, once it may be taken: a dropped item, or a magic or following one, which has no delay.
fn lying(host: &mut dyn ServerHost, entity: EntityRef) -> Option<ItemStack> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    match host.item_entity(entity) {
        Some(item) if item.pickup_delay(host)? < TOO_FRESH => item.stack(host),
        Some(_) => None,
        None => special_items::stack(host, entity),
    }
}

/// Leaves `rest` of the stack an entity is. False if that did not work.
fn leave(host: &mut dyn ServerHost, entity: EntityRef, rest: Option<ItemStack>) -> bool {
    match (host.item_entity(entity), rest) {
        (Some(item), Some(rest)) => item.set_stack(host, rest) == Ok(true),
        (Some(item), None) => lying_item::remove(host, item),
        (None, Some(rest)) => special_items::set_stack(host, entity, &rest),
        (None, None) => entity.discard(host),
    }
}

/// The item to go for: of those within its range of home, the one nearest to home.
fn find(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Target> {
    let golem = body::state(host, entity)?;
    let range = f64::from(golem.item_search_range());
    let home = home_middle(&golem);
    let level = entity.level(host)?;
    let low = home.map(|v| v - 0.5 - range);
    let high = home.map(|v| v + 0.5 + range);
    let mut found = Vec::new();
    for other in level.entities_in(host, low, high)? {
        let Some(stack) = lying(host, other) else {
            continue;
        };
        let Some(stack) = body::core_stack(host, entity, &stack) else {
            continue;
        };
        if let Some(at) = other.position(host).filter(|_| picks_up(&golem, &stack)) {
            let entity = other.id();
            found.push(Target { entity, at });
        }
    }
    nearest(home, range, &found)
}

fn nearest(home: [f64; 3], range: f64, found: &[Target]) -> Option<Target> {
    let away = |target: &Target| {
        let [x, y, z] = target.at;
        distance_sq([x, y + ITEM_MIDDLE, z], home)
    };
    let near = found.iter().filter(|t| away(t) <= range * range);
    near.min_by(|a, b| away(a).total_cmp(&away(b))).copied()
}

/// How many of a stack within reach the golem takes. Unlike when it goes for one, a part will do.
fn takes(golem: &GolemState, dropped: &CoreStack) -> u32 {
    let one = CoreStack {
        count: dropped.count.min(1),
        ..dropped.clone()
    };
    if picks_up(golem, &one) {
        dropped.count.min(golem.carry_space())
    } else {
        0
    }
}

fn load(golem: &mut GolemState, dropped: CoreStack, count: u32) {
    match &mut golem.carried {
        Some(held) => held.count += count,
        none => *none = Some(CoreStack { count, ..dropped }),
    }
}

/// Takes the first item within reach, if the golem stands still.
fn pick_up(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    if !stands_still(host, entity) {
        return false;
    }
    take_nearby(host, entity).is_some()
}

fn take_nearby(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let golem = body::state(host, entity)?;
    let level = entity.level(host)?;
    let [low, high] = entity.bounding_box(host)?;
    let nearby = level.entities_in(host, low.map(|v| v - REACH), high.map(|v| v + REACH))?;
    for other in nearby {
        let Some(there) = lying(host, other) else {
            continue;
        };
        let Some(stack) = body::core_stack(host, entity, &there) else {
            continue;
        };
        let count = takes(&golem, &stack);
        if count == 0 {
            continue;
        }
        if !leave(host, other, there.shrink(count)) {
            continue;
        }
        body::update(host, entity, |golem| load(golem, stack, count));
        let drawn = level.with_random(host, |random| random.next_float() - random.next_float());
        let pitch = (drawn.unwrap_or(0.0) * 0.7 + 1.0) * 2.0;
        entity.play_sound(host, "minecraft:entity.item.pickup", 0.2, pitch);
        return Some(());
    }
    None
}

/// Walks to the dropped item the tick chose. The tick picks it up when the walk is over.
#[derive(Default)]
struct Fetch {
    target: Option<u32>,
    trip: Trip,
}

impl Goal for Fetch {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        NOTES.noted(cx.mob().entity(), |note| note.target.is_some())
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let host = cx.host();
        let there = self.target.and_then(|id| host.entity(id));
        let there = there.is_some_and(|item| item.is_alive(host) == Some(true));
        there && self.trip.goes_on()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        *self = Self::default();
        if let Some(target) = NOTES.noted(cx.mob().entity(), |note| note.target) {
            self.target = Some(target.entity);
            self.trip = Trip::begin(cx, target.at, NEAR_SQ);
        }
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        self.trip.step(cx);
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        *self = Self::default();
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_fetch_item"
    }
}

// Places.

fn home_middle(golem: &GolemState) -> [f64; 3] {
    [golem.home.0, golem.home.1, golem.home.2].map(|v| f64::from(v) + 0.5)
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction as Side;
    use tc::golems::state::{Accessory, Core};

    const COBBLE: &str = "minecraft:cobblestone";
    const DIRT: &str = "minecraft:dirt";

    fn golem(core: Core) -> GolemState {
        GolemState::new(GolemKind::Wood, core, BlockPos(0, 64, 0), Side::Up)
    }

    fn at(entity: u32, x: f64) -> Target {
        let at = [0.5 + x, 64.5 - ITEM_MIDDLE, 0.5];
        Target { entity, at }
    }

    #[test]
    fn it_goes_for_the_item_nearest_to_home_and_none_beyond_its_range() {
        let home = home_middle(&golem(Core::Basic));
        let found = [at(1, 9.0), at(2, -3.0), at(3, 5.0)];
        assert_eq!(nearest(home, 10.0, &found).map(|t| t.entity), Some(2));
        assert_eq!(nearest(home, 10.0, &[at(1, 10.0)]), Some(at(1, 10.0)));
        assert_eq!(nearest(home, 10.0, &[at(1, 10.1)]), None);
    }

    #[test]
    fn spectacles_widen_its_range_to_twelve_blocks() {
        let mut golem = golem(Core::Basic);
        assert_eq!(golem.item_search_range(), 10);
        assert!(golem.fit(Accessory::Spectacles));
        assert_eq!(golem.item_search_range(), 12);
    }

    #[test]
    fn forty_go_home_in_loads_of_sixteen() {
        let mut golem = golem(Core::Basic);
        let mut lying = CoreStack::new(COBBLE, 40);
        let mut loads = Vec::new();
        while lying.count > 0 {
            let count = takes(&golem, &lying);
            assert!(count > 0);
            load(&mut golem, lying.clone(), count);
            lying.count -= count;
            loads.push(golem.carried.take().map(|held| held.count));
        }
        assert_eq!(loads, [Some(16), Some(16), Some(8)]);
    }

    #[test]
    fn it_fills_up_from_a_stack_in_reach_that_it_would_not_walk_to() {
        let mut golem = golem(Core::Basic);
        golem.carried = Some(CoreStack::new(COBBLE, 10));
        let lying = CoreStack::new(COBBLE, 20);
        assert!(!picks_up(&golem, &lying));
        assert_eq!(takes(&golem, &lying), 6);
        load(&mut golem, lying.clone(), 6);
        assert_eq!(golem.carried, Some(CoreStack::new(COBBLE, 16)));
        assert_eq!(takes(&golem, &lying), 0);
        assert_eq!(takes(&golem, &CoreStack::new(DIRT, 1)), 0);
    }

    #[test]
    fn with_the_intelligence_core_it_takes_what_its_filter_names() {
        let mut golem = golem(Core::Intelligence);
        assert!(takes(&golem, &CoreStack::new(DIRT, 3)) > 0);
        assert!(golem.set_filter(0, Some(CoreStack::new(COBBLE, 1))));
        assert_eq!(takes(&golem, &CoreStack::new(DIRT, 3)), 0);
        assert!(takes(&golem, &CoreStack::new(COBBLE, 3)) > 0);
    }

    #[test]
    fn what_the_container_has_no_room_for_stays_in_its_hands() {
        let held = CoreStack::new(COBBLE, 16);
        let left = left_over(held.clone(), 4);
        assert_eq!(left, Some(CoreStack::new(COBBLE, 4)));
        assert_eq!(left_over(held, 0), None);
    }

    #[test]
    fn it_reaches_its_container_from_beside_home() {
        let golem = golem(Core::Basic);
        assert!(near_home(&golem, [2.5, 64.0, 0.5]));
        assert!(!near_home(&golem, [2.8, 64.0, 0.5]));
    }

    #[test]
    fn the_goals_have_names_the_body_keeps() {
        for name in [AtContainer.name(), Fetch::default().name()] {
            assert!(name.starts_with("golem_"));
        }
    }
}
