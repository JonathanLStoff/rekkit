//! The clay golems' work: they fetch what their home container lacks from marked containers.
//!
//! The tick looks at the containers, takes and puts; the goals only walk, or keep the golem standing.
//! What to do next is [`plan`], which asks nothing of the engine.

use super::body;
use super::errand::{Errand, GoTo, Notes, StayAt, home_container, stands_still, takeable};
use super::gather::{AtContainer, put_home};
use crate::glue::blocks::marker::around;
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge, game};
use std::rc::Rc;
use tc::golems::state::{Accessory, Core, GolemKind, GolemState};
use tc::golems::supply::{Order, Slots, supply_orders, take_supply};
use tc::marker::{self, Marked, Marker, Pos};

/// Containers further than this (squared) are out of reach without a look into them.
const MAYBE_IN_REACH_SQ: f64 = 9.0;

pub fn register(r: &mut dyn Registrar) {
    for kind in [GolemKind::Clay, GolemKind::AdvancedClay] {
        r.entity_part(&body::entity_id(kind), Supplier);
    }
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    NOTES.left(event);
}

static NOTES: Notes<Errand> = Notes::new();

// What to do.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Nothing,
    Walk(Pos),
    Take {
        from: Marked,
        slot: usize,
        count: u32,
    },
}

/// What the golem sees when it looks.
struct View<'a> {
    golem: &'a GolemState,
    at: [f64; 3],
    markers: &'a [Marker],
    /// The slots of its home container, None without one.
    home: Option<&'a Slots>,
    /// Where it is walking to: it keeps to that while there is something to fetch.
    going: Option<Pos>,
    /// Whether it stands still, and so may take.
    still: bool,
}

/// The next thing for a golem with empty hands. `slots` answers what a marked container gives on that side.
fn plan(view: &View<'_>, mut slots: impl FnMut(Marked) -> Rc<Slots>) -> Plan {
    let golem = view.golem;
    let perceptive = golem.core == Core::Perception;
    let home = home_container(golem);
    for order in supply_orders(golem, view.home) {
        let mut offer = |from: Marked| {
            let space = golem.carry_space();
            let (slot, count) = take_supply(&slots(from), &order.stack, golem.toggle, space)?;
            Some(Plan::Take { from, slot, count })
        };
        if view.still
            && let Some(take) = take_beside(view, &order, home, &mut offer)
        {
            return take;
        }
        let Some(color) = order.colors.first() else {
            continue;
        };
        let range = marker::container_range(perceptive);
        let mut found = marker::containers(view.markers, view.at, *color, range);
        found.retain(|from| offer(*from).is_some());
        if found.is_empty() {
            continue;
        }
        // As in the original, the first item found anywhere is the one it goes for, even if it may not go there.
        found.retain(|from| from.pos != home);
        if let Some(going) = view.going
            && found.iter().any(|from| from.pos == going)
        {
            return Plan::Walk(going);
        }
        let walk = marker::walk_range(perceptive, golem.accessories.has(Accessory::Spectacles));
        let away = |from: &Marked| marker::middle_sq(view.at, from.pos);
        let near = found.iter().filter(|from| away(from) <= walk * walk);
        let nearest = near.min_by(|a, b| away(a).total_cmp(&away(b)));
        return nearest.map_or(Plan::Nothing, |from| Plan::Walk(from.pos));
    }
    Plan::Nothing
}

/// What it takes from a container in reach, by any colour of the order. Only containers that have the item count:
/// a nearer one without it does not hide them.
fn take_beside(
    view: &View<'_>,
    order: &Order,
    home: Pos,
    offer: &mut impl FnMut(Marked) -> Option<Plan>,
) -> Option<Plan> {
    let mut serving = view.markers.to_vec();
    for marker in &mut serving {
        let place = marker.pos;
        marker.near.containers.retain(|pos| {
            *pos != home
                && marker::middle_sq(view.at, *pos) <= MAYBE_IN_REACH_SQ
                && marker::touched(place, *pos)
                    .is_some_and(|side| offer(Marked { pos: *pos, side }).is_some())
        });
    }
    let each_marker = view.golem.kind.has_slot_colors();
    let from = order.colors.iter().find_map(|color| {
        let beside = marker::containers_beside(&serving, view.at, *color, each_marker);
        beside.first().copied()
    })?;
    offer(from)
}

// Each tick.

struct Supplier;

fn stay() -> StayAt {
    StayAt {
        notes: &NOTES,
        name: "golem_at_supply",
    }
}

fn go() -> GoTo {
    GoTo::new(&NOTES, "golem_go_to_supply")
}

#[mod_api::horizon_part]
impl EntityPart for Supplier {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(1, AtContainer);
        goals.add_goal(2, stay());
        goals.add_goal(3, go());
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
    let Some(level) = entity.level(host) else {
        return;
    };
    let due = NOTES.due(host, entity);
    if put_home(host, entity) || due {
        let target = work(host, level, entity);
        NOTES.noted(entity, |note| note.target = target);
    }
}

/// Takes from a container in reach; else answers where to walk.
fn work(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef) -> Option<Pos> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    let golem = body::state(host, entity).filter(|golem| golem.carried.is_none())?;
    let at = entity.position(host)?;
    let markers = around(&*host, level, at);
    if markers.is_empty() {
        return None;
    }
    let still = stands_still(host, entity);
    let home = read(host, level, home_container(&golem), golem.home_facing);
    let view = View {
        golem: &golem,
        at,
        markers: &markers,
        home: home.as_deref(),
        going: NOTES.noted(entity, |note| note.target),
        still,
    };
    let mut seen: Vec<(Marked, Rc<Slots>)> = Vec::new();
    let next = plan(&view, |from| {
        if let Some((_, slots)) = seen.iter().find(|(marked, _)| *marked == from) {
            return slots.clone();
        }
        let slots: Rc<Slots> = takeable(host, level, from).into();
        seen.push((from, slots.clone()));
        slots
    });
    match next {
        Plan::Nothing => None,
        Plan::Walk(to) => Some(to),
        Plan::Take { from, slot, count } => {
            let (_, slots) = seen.iter().find(|(marked, _)| *marked == from)?;
            let stack = slots.get(slot)?.clone()?;
            let wanted = CoreStack { count, ..stack };
            take(host, level, entity, from, slot, wanted);
            None
        }
    }
}

/// The slots of the container at `pos` that its `side` shows: of a double chest, both halves.
fn read(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    side: Side,
) -> Option<Vec<Option<CoreStack>>> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let slots = Game::at(host, level).native_container_slots(pos, game::face(side))?;
    let stacks = slots
        .iter()
        .map(|view| view.stack.as_ref().map(bridge::stack));
    Some(stacks.collect())
}

fn take(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    from: Marked,
    slot: usize,
    wanted: CoreStack,
) {
    let side = game::face(from.side);
    let count = Game::at(host, level).native_extract_item(from.pos, side, slot, wanted.count);
    if count == 0 {
        return;
    }
    let taken = CoreStack { count, ..wanted };
    // Once through the engine's stack, for the item's own stack size.
    let sized = body::engine_stack(host, entity, &taken)
        .and_then(|stack| body::core_stack(host, entity, &stack));
    body::update(host, entity, |golem| {
        golem.carried = Some(sized.unwrap_or(taken));
    });
    NOTES.used(host, level, entity, from.pos);
}

#[cfg(test)]
mod tests {
    use super::super::errand::given;
    use super::*;
    use rekkit_core::grid::BlockPos;
    use tc::marker::Neighbours;

    const COBBLE: &str = "minecraft:cobblestone";
    const DIRT: &str = "minecraft:dirt";
    /// The container of a golem whose home is the block above it.
    const HOME: Pos = [0, 63, 0];

    fn golem(kind: GolemKind, core: Core, filter: &[(&str, u32)]) -> GolemState {
        let mut golem = GolemState::new(kind, core, BlockPos(0, 64, 0), Side::Up);
        for (slot, (id, count)) in filter.iter().enumerate() {
            assert!(golem.set_filter(slot, Some(CoreStack::new(*id, *count))));
        }
        golem
    }

    fn clay(count: u32) -> GolemState {
        golem(GolemKind::Clay, Core::Basic, &[(COBBLE, count)])
    }

    /// Chests in a row at the golem's height, each with a marker on its top.
    #[derive(Default)]
    struct World {
        chests: Vec<(Pos, Vec<Option<CoreStack>>)>,
        markers: Vec<Marker>,
        home: Vec<Option<CoreStack>>,
    }

    impl World {
        fn chest(mut self, x: i32, color: u8, holds: &[(&str, u32)]) -> Self {
            self.put([x, 64, 0], color, holds);
            self
        }

        fn put(&mut self, pos: Pos, color: u8, holds: &[(&str, u32)]) {
            let stacks = holds.iter().map(|(id, n)| Some(CoreStack::new(*id, *n)));
            self.chests.push((pos, stacks.collect()));
            let near = Neighbours {
                containers: vec![pos],
                ..Neighbours::default()
            };
            let pos = [pos[0], pos[1] + 1, pos[2]];
            self.markers.push(Marker { pos, color, near });
        }

        fn stocked(mut self, id: &str, count: u32) -> Self {
            self.home = vec![Some(CoreStack::new(id, count))];
            self
        }

        fn look(&self, golem: &GolemState, x: f64, still: bool, going: Option<Pos>) -> Plan {
            let view = View {
                golem,
                at: [x + 0.5, 64.0, 0.5],
                markers: &self.markers,
                home: Some(&self.home),
                going,
                still,
            };
            plan(&view, |from| {
                let chest = self.chests.iter().find(|(pos, _)| *pos == from.pos);
                chest.map_or_else(Vec::new, |(_, held)| held.clone()).into()
            })
        }

        fn at_home(&self, golem: &GolemState) -> Plan {
            self.look(golem, 0.0, true, None)
        }

        /// What a golem standing at `x` takes: chest, slot and count.
        fn taken(&self, golem: &GolemState, x: f64) -> Option<(i32, usize, u32)> {
            match self.look(golem, x, true, None) {
                Plan::Take { from, slot, count } => Some((from.pos[0], slot, count)),
                _ => None,
            }
        }
    }

    fn walk(x: i32) -> Plan {
        Plan::Walk([x, 64, 0])
    }

    #[test]
    fn it_goes_to_the_nearest_container_with_the_item() {
        let world = World::default()
            .chest(12, 0, &[(COBBLE, 5)])
            .chest(4, 0, &[(DIRT, 5)])
            .chest(8, 0, &[(COBBLE, 5)]);
        assert_eq!(world.at_home(&clay(20)), walk(8));
    }

    #[test]
    fn it_stays_when_nothing_is_missing_or_marked() {
        let mut world = World::default()
            .chest(5, 0, &[(COBBLE, 64)])
            .stocked(COBBLE, 20);
        assert_eq!(world.at_home(&clay(20)), Plan::Nothing);
        let no_filter = golem(GolemKind::Clay, Core::Basic, &[]);
        assert_eq!(world.at_home(&no_filter), Plan::Nothing);
        assert_eq!(world.at_home(&clay(40)), walk(5));
        world.markers.clear();
        assert_eq!(world.at_home(&clay(40)), Plan::Nothing);
    }

    #[test]
    fn it_takes_what_is_missing_and_no_more_than_it_carries() {
        let world = World::default().chest(5, 0, &[(DIRT, 10), (COBBLE, 60)]);
        assert_eq!(world.taken(&clay(24), 4.0), Some((5, 1, 16)));
        let world = world.stocked(COBBLE, 16);
        assert_eq!(world.taken(&clay(24), 4.0), Some((5, 1, 8)));
        let world = world.stocked(COBBLE, 24);
        assert_eq!(world.look(&clay(24), 4.0, true, None), Plan::Nothing);
    }

    #[test]
    fn at_any_amount_it_takes_full_loads_for_a_filter_of_one() {
        let world = World::default()
            .chest(5, 0, &[(COBBLE, 40)])
            .stocked(COBBLE, 64);
        let mut golem = clay(1);
        golem.toggle = true;
        assert_eq!(world.taken(&golem, 4.0), Some((5, 0, 16)));
    }

    #[test]
    fn it_takes_only_when_it_stands_still() {
        let world = World::default().chest(5, 0, &[(COBBLE, 40)]);
        assert_eq!(world.look(&clay(20), 4.0, false, None), walk(5));
    }

    #[test]
    fn it_never_takes_from_its_home() {
        let mut world = World::default();
        world.put(HOME, 0, &[(COBBLE, 9)]);
        assert_eq!(world.at_home(&clay(20)), Plan::Nothing);
    }

    #[test]
    fn a_nearer_container_without_the_item_is_no_hindrance() {
        let world = World::default()
            .chest(5, 0, &[(DIRT, 5)])
            .chest(6, 0, &[(COBBLE, 5)]);
        assert_eq!(world.taken(&clay(20), 4.6), Some((6, 0, 5)));
    }

    #[test]
    fn a_furnace_that_only_shows_its_fuel_does_not_hide_a_chest_further_away() {
        let coal = "minecraft:coal";
        let mut world = World::default()
            .chest(3, 0, &[(coal, 8)])
            .chest(8, 0, &[(coal, 8)]);
        let golem = golem(GolemKind::Clay, Core::Basic, &[(coal, 8)]);
        assert_eq!(world.at_home(&golem), walk(3));
        let furnace = &mut world.chests[0].1;
        *furnace = given(std::mem::take(furnace), |_| false);
        assert_eq!(world.at_home(&golem), walk(8));
        assert_eq!(world.look(&golem, 2.0, true, None), walk(8));
        assert_eq!(world.taken(&golem, 7.0), Some((8, 0, 8)));
    }

    #[test]
    fn a_plain_one_goes_by_its_color_not_by_nearness() {
        let world = World::default()
            .chest(3, 1, &[(COBBLE, 8)])
            .chest(8, 0, &[(COBBLE, 8)]);
        let mut golem = clay(8);
        assert_eq!(world.at_home(&golem), walk(3));
        golem.color = 0;
        assert_eq!(world.at_home(&golem), walk(8));
        assert_eq!(world.look(&golem, 2.0, true, None), walk(8));
        golem.color = 5;
        assert_eq!(world.at_home(&golem), Plan::Nothing);
    }

    #[test]
    fn an_advanced_one_goes_by_the_color_of_the_slot() {
        let both = [(COBBLE, 8), (DIRT, 8)];
        let world = World::default().chest(3, 1, &both).chest(8, 0, &both);
        let filter = [(COBBLE, 4), (DIRT, 4)];
        let mut golem = golem(GolemKind::AdvancedClay, Core::Basic, &filter);
        golem.cycle_slot_color(0, true);
        golem.cycle_slot_color(1, true);
        golem.cycle_slot_color(1, true);
        assert_eq!([golem.slot_color(0), golem.slot_color(1)], [0, 1]);
        assert_eq!(world.look(&golem, 2.0, true, None), walk(8));
        let world = world.stocked(COBBLE, 4);
        assert_eq!(world.taken(&golem, 2.0), Some((3, 1, 4)));
    }

    #[test]
    fn spectacles_and_perception_let_it_walk_further() {
        let reaches = |golem: &GolemState, x| {
            let world = World::default().chest(x, 0, &[(COBBLE, 8)]);
            world.at_home(golem) == walk(x)
        };
        let plain = clay(8);
        assert!(reaches(&plain, 19) && !reaches(&plain, 20));
        let mut seeing = clay(8);
        assert!(seeing.fit(Accessory::Spectacles));
        assert!(reaches(&seeing, 23) && !reaches(&seeing, 24));
        let perceptive = golem(GolemKind::Clay, Core::Perception, &[(COBBLE, 8)]);
        assert!(reaches(&perceptive, 31) && !reaches(&perceptive, 32));
    }

    #[test]
    fn it_keeps_to_the_container_it_walks_to() {
        let world = World::default()
            .chest(6, 0, &[(COBBLE, 8)])
            .chest(-7, 0, &[(COBBLE, 8)]);
        let going = |x| world.look(&clay(8), 0.0, false, Some([x, 64, 0]));
        assert_eq!(going(-7), walk(-7));
        assert_eq!(going(3), walk(6));
    }

    #[test]
    fn the_goals_have_names_the_body_keeps() {
        for name in [stay().name(), go().name()] {
            assert!(name.starts_with("golem_"));
        }
    }
}
