//! The stone golems' work: they empty their home container into marked containers.
//!
//! The tick takes and puts; the goals only walk, or keep the golem standing. Where a load goes is [`plan`], which
//! asks nothing of the engine. A load that fits nowhere stays in the golem's hands, as in the original.

use super::body;
use super::errand::{Errand, GoTo, Notes, StayAt, home_container, left_over, stands_still};
use crate::glue::blocks::marker::around;
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::{Game, bridge, game};
use tc::golems::state::{Accessory, Core, GolemKind, GolemState};
use tc::golems::supply::{delivery_colors, take_from_home};
use tc::marker::{self, Marked, Marker, Pos};

/// Closer than this to the middle of its home block (squared), it takes from its container.
const HOME_REACH_SQ: f64 = 6.0;
/// Containers further than this (squared) are out of reach without asking for room in them.
const MAYBE_IN_REACH_SQ: f64 = 9.0;

pub fn register(r: &mut dyn Registrar) {
    for kind in [GolemKind::Stone, GolemKind::AdvancedStone] {
        r.entity_part(&body::entity_id(kind), Provider);
    }
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    NOTES.left(event);
}

static NOTES: Notes<Errand> = Notes::new();

// Where to bring a load.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Nothing,
    Walk(Pos),
    Put(Marked),
}

/// What the golem sees when it looks.
struct View<'a> {
    golem: &'a GolemState,
    at: [f64; 3],
    markers: &'a [Marker],
    /// Where it is walking to: it keeps to that while there is room.
    going: Option<Pos>,
    /// Whether it stands still, and so may put.
    still: bool,
}

/// The next thing for a golem with a load. `fits` answers whether a marked container takes any of it.
fn plan(view: &View<'_>, mut fits: impl FnMut(Marked) -> bool) -> Plan {
    let golem = view.golem;
    let home = home_container(golem);
    let colors = delivery_colors(golem);
    if view.still
        && let Some(to) = put_beside(view, &colors, home, &mut fits)
    {
        return Plan::Put(to);
    }
    let perceptive = golem.core == Core::Perception;
    let range = marker::container_range(perceptive);
    let walk = marker::walk_range(perceptive, golem.accessories.has(Accessory::Spectacles));
    let away = |to: &Marked| marker::middle_sq(view.at, to.pos);
    let mut found: Vec<Marked> = colors
        .iter()
        .flat_map(|color| marker::containers(view.markers, view.at, *color, range))
        .filter(|to| to.pos != home && away(to) <= walk * walk)
        .collect();
    // First the one it is on its way to, then the nearest.
    found.sort_by(|a, b| {
        let other = |to: &Marked| view.going != Some(to.pos);
        let order = other(a).cmp(&other(b));
        order.then_with(|| away(a).total_cmp(&away(b)))
    });
    let to = found.into_iter().find(|to| fits(*to));
    to.map_or(Plan::Nothing, |to| Plan::Walk(to.pos))
}

/// The container in reach that it puts its load in. Only containers with room count: a nearer full one does not
/// hide them.
fn put_beside(
    view: &View<'_>,
    colors: &[i8],
    home: Pos,
    fits: &mut impl FnMut(Marked) -> bool,
) -> Option<Marked> {
    let mut roomy = view.markers.to_vec();
    for marker in &mut roomy {
        let place = marker.pos;
        let served = colors
            .iter()
            .any(|color| marker::fits(marker.color, *color));
        marker.near.containers.retain(|pos| {
            served
                && *pos != home
                && marker::middle_sq(view.at, *pos) <= MAYBE_IN_REACH_SQ
                && marker::touched(place, *pos).is_some_and(|side| fits(Marked { pos: *pos, side }))
        });
    }
    let each_marker = view.golem.kind.has_slot_colors();
    colors.iter().find_map(|color| {
        let beside = marker::containers_beside(&roomy, view.at, *color, each_marker);
        beside.first().copied()
    })
}

fn near_home(golem: &GolemState, at: [f64; 3]) -> bool {
    let home = [golem.home.0, golem.home.1, golem.home.2];
    marker::middle_sq(at, home) <= HOME_REACH_SQ
}

// Each tick.

struct Provider;

fn stay() -> StayAt {
    StayAt {
        notes: &NOTES,
        name: "golem_at_provided",
    }
}

fn go() -> GoTo {
    GoTo::new(&NOTES, "golem_go_to_provide")
}

#[mod_api::horizon_part]
impl EntityPart for Provider {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(1, stay());
        goals.add_goal(2, go());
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
    if due {
        let target = work(host, level, entity);
        NOTES.noted(entity, |note| note.target = target);
    }
}

/// Takes a load at home, or puts it in a container in reach; else answers where to walk.
fn work(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef) -> Option<Pos> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    let golem = body::state(host, entity)?;
    let at = entity.position(host)?;
    let still = stands_still(host, entity);
    let Some(carried) = &golem.carried else {
        if still && near_home(&golem, at) {
            take(host, level, entity, &golem);
        }
        return None;
    };
    let markers = around(&*host, level, at);
    let view = View {
        golem: &golem,
        at,
        markers: &markers,
        going: NOTES.noted(entity, |note| note.target),
        still,
    };
    let load = bridge::engine_stack(carried);
    let next = plan(&view, |to| {
        level.is_loaded(host, to.pos)
            && Game::at(host, level).native_fits(to.pos, game::face(to.side), &load)
    });
    match next {
        Plan::Nothing => None,
        Plan::Walk(to) => Some(to),
        Plan::Put(to) => {
            put(host, level, entity, to, carried);
            None
        }
    }
}

/// Takes the first stack its filter lets through out of its home container.
fn take(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, golem: &GolemState) {
    let pos = home_container(golem);
    let side = game::face(golem.home_facing);
    if !level.is_loaded(host, pos) {
        return;
    }
    let Some(slots) = Game::at(host, level).native_container_slots(pos, side) else {
        return;
    };
    let mut slots: Vec<Option<CoreStack>> = slots
        .iter()
        .map(|view| view.stack.as_ref().map(bridge::stack))
        .collect();
    while let Some((slot, most)) = take_from_home(&slots, golem.filter(), golem.carry_space()) {
        let Some(stack) = slots[slot].take() else {
            return;
        };
        let count = Game::at(host, level).native_extract_item(pos, side, slot, most);
        if count == 0 {
            // A slot that gives nothing out: on to the next.
            continue;
        }
        let taken = CoreStack { count, ..stack };
        // Once through the engine's stack, for the item's own stack size.
        let sized = body::engine_stack(host, entity, &taken)
            .and_then(|stack| body::core_stack(host, entity, &stack));
        body::update(host, entity, |golem| {
            golem.carried = Some(sized.unwrap_or(taken));
        });
        NOTES.used(host, level, entity, pos);
        return;
    }
}

fn put(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    to: Marked,
    carried: &CoreStack,
) {
    let load = bridge::engine_stack(carried);
    let rest = Game::at(host, level)
        .native_insert_item(to.pos, game::face(to.side), load)
        .map_or(0, |rest| rest.count);
    if rest >= carried.count {
        return;
    }
    body::update(host, entity, |golem| {
        golem.carried = golem.carried.take().and_then(|held| left_over(held, rest));
    });
    NOTES.used(host, level, entity, to.pos);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction as Side;
    use tc::marker::Neighbours;

    const COBBLE: &str = "minecraft:cobblestone";
    const DIRT: &str = "minecraft:dirt";
    /// The container of a golem whose home is the block above it.
    const HOME: Pos = [0, 63, 0];

    fn golem(kind: GolemKind, core: Core, filter: &[&str]) -> GolemState {
        let mut golem = GolemState::new(kind, core, BlockPos(0, 64, 0), Side::Up);
        for (slot, id) in filter.iter().enumerate() {
            assert!(golem.set_filter(slot, Some(CoreStack::new(*id, 1))));
        }
        golem
    }

    fn loaded(kind: GolemKind, core: Core, filter: &[&str], load: &str) -> GolemState {
        let mut golem = golem(kind, core, filter);
        golem.carried = Some(CoreStack::new(load, 16));
        golem
    }

    fn stone() -> GolemState {
        loaded(GolemKind::Stone, Core::Basic, &[COBBLE], COBBLE)
    }

    /// A marker on the top of the container at `pos`.
    fn mark(pos: Pos, color: u8) -> Marker {
        let near = Neighbours {
            containers: vec![pos],
            ..Neighbours::default()
        };
        let pos = [pos[0], pos[1] + 1, pos[2]];
        Marker { pos, color, near }
    }

    /// Chests at the golem's height: x and colour.
    fn chests(at: &[(i32, u8)]) -> Vec<Marker> {
        at.iter().map(|(x, c)| mark([*x, 64, 0], *c)).collect()
    }

    struct Look<'a> {
        x: f64,
        still: bool,
        going: Option<i32>,
        full: &'a [i32],
    }

    const AT_HOME: Look<'static> = Look {
        x: 0.0,
        still: true,
        going: None,
        full: &[],
    };

    fn look(golem: &GolemState, markers: &[Marker], look: &Look<'_>) -> Plan {
        let view = View {
            golem,
            at: [look.x + 0.5, 64.0, 0.5],
            markers,
            going: look.going.map(|x| [x, 64, 0]),
            still: look.still,
        };
        plan(&view, |to| !look.full.contains(&to.pos[0]))
    }

    fn walk(x: i32) -> Plan {
        Plan::Walk([x, 64, 0])
    }

    fn put(x: i32) -> Plan {
        let pos = [x, 64, 0];
        Plan::Put(Marked {
            pos,
            side: Side::Up,
        })
    }

    #[test]
    fn it_goes_to_the_nearest_container_with_room() {
        let markers = chests(&[(12, 0), (4, 0), (8, 0)]);
        assert_eq!(look(&stone(), &markers, &AT_HOME), walk(4));
        let full = Look {
            full: &[4],
            ..AT_HOME
        };
        assert_eq!(look(&stone(), &markers, &full), walk(8));
        let all_full = Look {
            full: &[4, 8, 12],
            ..AT_HOME
        };
        assert_eq!(look(&stone(), &markers, &all_full), Plan::Nothing);
    }

    #[test]
    fn without_markers_or_a_load_it_goes_nowhere() {
        assert_eq!(look(&stone(), &[], &AT_HOME), Plan::Nothing);
        let empty = golem(GolemKind::Stone, Core::Basic, &[COBBLE]);
        assert_eq!(look(&empty, &chests(&[(4, 0)]), &AT_HOME), Plan::Nothing);
    }

    #[test]
    fn it_puts_only_when_it_stands_still_beside_the_container() {
        let markers = chests(&[(5, 0)]);
        let there = Look { x: 4.0, ..AT_HOME };
        assert_eq!(look(&stone(), &markers, &there), put(5));
        let walking = Look {
            still: false,
            ..there
        };
        assert_eq!(look(&stone(), &markers, &walking), walk(5));
    }

    #[test]
    fn a_nearer_full_container_is_no_hindrance() {
        let markers = chests(&[(5, 0), (6, 0)]);
        let between = Look {
            x: 4.6,
            full: &[5],
            ..AT_HOME
        };
        assert_eq!(look(&stone(), &markers, &between), put(6));
    }

    #[test]
    fn it_never_brings_a_load_to_its_home() {
        assert_eq!(look(&stone(), &[mark(HOME, 0)], &AT_HOME), Plan::Nothing);
    }

    #[test]
    fn a_plain_one_goes_by_its_color_not_by_nearness() {
        let markers = chests(&[(3, 1), (8, 0)]);
        let mut golem = stone();
        assert_eq!(look(&golem, &markers, &AT_HOME), walk(3));
        golem.color = 0;
        assert_eq!(look(&golem, &markers, &AT_HOME), walk(8));
        let beside_orange = Look { x: 2.0, ..AT_HOME };
        assert_eq!(look(&golem, &markers, &beside_orange), walk(8));
        golem.color = 5;
        assert_eq!(look(&golem, &markers, &AT_HOME), Plan::Nothing);
    }

    #[test]
    fn an_advanced_one_goes_by_the_color_of_the_slot() {
        let markers = chests(&[(3, 1), (8, 0)]);
        let carrying = |load| {
            let filter = [COBBLE, DIRT];
            let mut golem = loaded(GolemKind::AdvancedStone, Core::Basic, &filter, load);
            golem.cycle_slot_color(0, true);
            golem.cycle_slot_color(1, true);
            golem.cycle_slot_color(1, true);
            golem
        };
        assert_eq!(look(&carrying(COBBLE), &markers, &AT_HOME), walk(8));
        assert_eq!(look(&carrying(DIRT), &markers, &AT_HOME), walk(3));
        let beside_orange = Look { x: 2.0, ..AT_HOME };
        assert_eq!(look(&carrying(COBBLE), &markers, &beside_orange), walk(8));
        assert_eq!(look(&carrying(DIRT), &markers, &beside_orange), put(3));
    }

    #[test]
    fn an_advanced_one_without_a_filter_uses_only_the_colors_set() {
        let markers = chests(&[(3, 1), (8, 0)]);
        let mut golem = loaded(GolemKind::AdvancedStone, Core::Basic, &[], COBBLE);
        assert_eq!(look(&golem, &markers, &AT_HOME), walk(3));
        golem.cycle_slot_color(4, true);
        assert_eq!(look(&golem, &markers, &AT_HOME), walk(8));
    }

    #[test]
    fn spectacles_and_perception_let_it_walk_further() {
        let reaches = |golem: &GolemState, x| look(golem, &chests(&[(x, 0)]), &AT_HOME) == walk(x);
        assert!(reaches(&stone(), 19) && !reaches(&stone(), 20));
        let mut seeing = stone();
        assert!(seeing.fit(Accessory::Spectacles));
        assert!(reaches(&seeing, 23) && !reaches(&seeing, 24));
        let perceptive = loaded(GolemKind::Stone, Core::Perception, &[COBBLE], COBBLE);
        assert!(reaches(&perceptive, 31) && !reaches(&perceptive, 32));
    }

    #[test]
    fn it_keeps_to_the_container_it_walks_to_while_there_is_room() {
        let markers = chests(&[(6, 0), (-7, 0)]);
        let mut on_its_way = Look {
            still: false,
            going: Some(-7),
            ..AT_HOME
        };
        assert_eq!(look(&stone(), &markers, &on_its_way), walk(-7));
        on_its_way.full = &[-7];
        assert_eq!(look(&stone(), &markers, &on_its_way), walk(6));
    }

    #[test]
    fn it_takes_only_near_home() {
        assert!(near_home(&stone(), [0.5, 64.0, 0.5]));
        assert!(near_home(&stone(), [2.8, 64.0, 0.5]));
        assert!(!near_home(&stone(), [3.0, 64.0, 0.5]));
    }

    #[test]
    fn what_a_container_has_no_room_for_stays_in_its_hands() {
        let held = CoreStack::new(COBBLE, 16);
        assert_eq!(left_over(held.clone(), 0), None);
        assert_eq!(left_over(held, 6), Some(CoreStack::new(COBBLE, 6)));
    }

    #[test]
    fn their_health_and_filters_are_the_originals() {
        let slots = |kind, core| golem(kind, core, &[]).filter().len();
        assert_eq!(slots(GolemKind::Stone, Core::Basic), 1);
        assert_eq!(slots(GolemKind::Stone, Core::Intelligence), 3);
        assert_eq!(slots(GolemKind::AdvancedStone, Core::Basic), 6);
        for kind in [GolemKind::Stone, GolemKind::AdvancedStone] {
            let golem = golem(kind, Core::Basic, &[]);
            assert_eq!((golem.max_health(), golem.slot_limit()), (15, 1));
        }
    }

    #[test]
    fn the_goals_have_names_the_body_keeps() {
        for name in [stay().name(), go().name()] {
            assert!(name.starts_with("golem_"));
        }
    }
}
