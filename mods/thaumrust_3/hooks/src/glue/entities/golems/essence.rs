//! The tallow golem's work at an alembic: it fills glass phials from the alembics around its crucible, pours them into
//! marked jars or puts them in marked containers, and fetches new glass phials from marked containers.
//!
//! The tick fills, pours, puts and takes; the goals only walk, or keep the golem standing. What to do next is
//! [`plan`], which asks the world only through [`Look`]. Its slot holds the glass phials, its hands the filled ones.

use super::body;
use super::errand::{
    Errand, GoTo, Notes, StayAt, home_container, left_over, stands_still, takeable,
};
use crate::glue::blocks::{alembic, marker::around, warded_jar};
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge, game};
use tc::alembic::Alembic;
use tc::aspects::aspect::Aspect;
use tc::crucible::{FILL_SOUND, fill_pitch};
use tc::golems::state::{Accessory, Core, GolemKind, GolemState, TallowJob};
use tc::golems::supply::{missing_phials, take_supply};
use tc::marker::{self, Marked, Marker, Pos};
use tc::warded_jar::{ASPECT, CAPACITY, Jar};

const EMPTY: &str = "thaumrust_3:glass_phial";
const FILLED: &str = "thaumrust_3:essentia_phial";
/// What one phial holds.
const DOSE: i32 = 8;

/// How near it stands to the middle of its alembic to empty it, squared.
const HOME_REACH_SQ: f64 = 6.0;
/// Containers further than this (squared) are out of reach without a look into them.
const MAYBE_IN_REACH_SQ: f64 = 9.0;
const FILL_VOLUME: f32 = 0.25;
const POUR_VOLUME: f32 = 0.15;

/// The sides of the crucible in the order it looks for alembics.
const AROUND: [Side; 4] = [Side::North, Side::South, Side::West, Side::East];

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(&body::entity_id(GolemKind::Tallow), EssenceCarrier);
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
    /// Fill a phial at this alembic.
    Fill(Pos, Aspect),
    /// Pour the filled phials into this jar.
    Pour(Pos, Aspect),
    /// Put the load in this container.
    Put(Marked),
    /// Take glass phials.
    Take {
        from: Marked,
        slot: usize,
        count: u32,
    },
}

/// What a golem asks the world.
trait Look {
    /// The crucible its alembic at `home` hangs on; None without an alembic there.
    fn crucible(&mut self, home: Pos) -> Option<Pos>;
    fn alembic(&mut self, pos: Pos) -> Option<Alembic>;
    fn jar(&mut self, pos: Pos) -> Option<Jar>;
    /// Whether this container takes any of the golem's load.
    fn fits(&mut self, to: Marked) -> bool;
    /// The slots this container shows on that side.
    fn slots(&mut self, from: Marked) -> Vec<Option<CoreStack>>;
}

struct View<'a> {
    golem: &'a GolemState,
    at: [f64; 3],
    markers: &'a [Marker],
    /// Where it is walking to: it keeps to that while it is of use.
    going: Option<Pos>,
    /// Whether it stands still, and so may use its hands.
    still: bool,
}

/// The next thing, in the order of the original's goals.
fn plan(view: &View<'_>, look: &mut impl Look) -> Plan {
    let golem = view.golem;
    if golem.tallow_job != TallowJob::Alembic {
        return Plan::Nothing;
    }
    if view.still
        && let Some(fill) = fill(view, look)
    {
        return fill;
    }
    if let Some(aspect) = golem.carried.as_ref().and_then(aspect_in)
        && let Some(jar) = to_jar(view, aspect, look)
    {
        return jar;
    }
    if golem.carried.is_some() {
        if let Some(to) = container_beside(view, |to| look.fits(to)) {
            return Plan::Put(to);
        }
        if let Some(to) = container_away(view, |to| look.fits(to)) {
            return Plan::Walk(to);
        }
    }
    if held(golem).is_some() {
        return Plan::Nothing;
    }
    let wanted = missing_phials(None, &CoreStack::new(EMPTY, 1));
    let space = golem.carry_space();
    let mut offer = |from| take_supply(&look.slots(from), &wanted, false, space);
    if let Some(from) = container_beside(view, |from| offer(from).is_some())
        && let Some((slot, count)) = offer(from)
    {
        return Plan::Take { from, slot, count };
    }
    container_away(view, |from| offer(from).is_some()).map_or(Plan::Nothing, Plan::Walk)
}

/// What is in its slot.
fn held(golem: &GolemState) -> Option<&CoreStack> {
    golem.filter().first()?.as_ref()
}

/// The aspect in a stack of filled phials.
fn aspect_in(stack: &CoreStack) -> Option<Aspect> {
    if stack.item_id != FILLED {
        return None;
    }
    let data = bridge::custom_data_text(stack.extra.as_deref());
    Aspect::from_key(data.get(ASPECT)?)
}

/// An alembic around its crucible with a whole phial of what it may add to its load.
fn fill(view: &View<'_>, look: &mut impl Look) -> Option<Plan> {
    let golem = view.golem;
    held(golem).filter(|phials| phials.item_id == EMPTY && phials.count > 0)?;
    let home = home_container(golem);
    if golem.carry_space() == 0 || marker::middle_sq(view.at, home) > HOME_REACH_SQ {
        return None;
    }
    let crucible = look.crucible(home)?;
    AROUND.into_iter().find_map(|side| {
        let pos = marker::beside(crucible, side);
        let (aspect, amount) = look.alembic(pos)?.contents()?;
        let alike = golem
            .carried
            .as_ref()
            .is_none_or(|load| aspect_in(load) == Some(aspect));
        (alike && amount >= DOSE).then_some(Plan::Fill(pos, aspect))
    })
}

/// Pours into a marked jar in reach, or walks to one. Jars that have the aspect come before empty ones.
fn to_jar(view: &View<'_>, aspect: Aspect, look: &mut impl Look) -> Option<Plan> {
    let golem = view.golem;
    let mut best = |found: Vec<Marked>| {
        let mut fitting: Vec<(bool, Pos)> = found
            .iter()
            .filter_map(|jar| {
                let contents = look.jar(jar.pos)?.contents();
                (doses_into(contents, aspect) > 0).then_some((contents.is_none(), jar.pos))
            })
            .collect();
        fitting.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| by_way(view, a.1, b.1)));
        fitting.first().map(|(_, pos)| *pos)
    };
    if view.still
        && let Some(jar) = best(marker::jars_beside(view.markers, view.at, golem.color))
    {
        return Some(Plan::Pour(jar, aspect));
    }
    let range = walk_range(golem);
    let away = marker::jars(view.markers, view.at, golem.color, range);
    best(away).map(Plan::Walk)
}

/// How many whole phials of `aspect` go into a jar that holds this.
fn doses_into(contents: Option<(Aspect, i32)>, aspect: Aspect) -> u32 {
    let amount = match contents {
        Some((inside, _)) if inside != aspect => return 0,
        Some((_, amount)) => amount,
        None => 0,
    };
    u32::try_from((CAPACITY - amount) / DOSE).unwrap_or(0)
}

/// First the place it is on its way to, then the nearest.
fn by_way(view: &View<'_>, a: Pos, b: Pos) -> std::cmp::Ordering {
    let other = |pos: Pos| view.going != Some(pos);
    let away = |pos: Pos| marker::middle_sq(view.at, pos);
    let order = other(a).cmp(&other(b));
    order.then_with(|| away(a).total_cmp(&away(b)))
}

fn walk_range(golem: &GolemState) -> f64 {
    let perceptive = golem.core == Core::Perception;
    marker::walk_range(perceptive, golem.accessories.has(Accessory::Spectacles))
}

/// The marked container in reach that is of use. A nearer one that is not does not hide it.
fn container_beside(view: &View<'_>, mut of_use: impl FnMut(Marked) -> bool) -> Option<Marked> {
    if !view.still {
        return None;
    }
    let color = view.golem.color;
    let mut useful = view.markers.to_vec();
    for marker in &mut useful {
        let place = marker.pos;
        let served = marker::fits(marker.color, color);
        marker.near.containers.retain(|pos| {
            served
                && marker::middle_sq(view.at, *pos) <= MAYBE_IN_REACH_SQ
                && marker::touched(place, *pos)
                    .is_some_and(|side| of_use(Marked { pos: *pos, side }))
        });
    }
    let beside = marker::containers_beside(&useful, view.at, color, false);
    beside.first().copied()
}

/// The marked container to walk to.
fn container_away(view: &View<'_>, mut of_use: impl FnMut(Marked) -> bool) -> Option<Pos> {
    let golem = view.golem;
    let range = marker::container_range(golem.core == Core::Perception);
    let walk = walk_range(golem);
    let mut found = marker::containers(view.markers, view.at, golem.color, range);
    found.retain(|to| marker::middle_sq(view.at, to.pos) <= walk * walk);
    found.sort_by(|a, b| by_way(view, a.pos, b.pos));
    let to = found.into_iter().find(|to| of_use(*to));
    to.map(|to| to.pos)
}

// Each tick.

struct EssenceCarrier;

fn stay() -> StayAt {
    StayAt {
        notes: &NOTES,
        name: "golem_at_phials",
    }
}

fn go() -> GoTo {
    GoTo::new(&NOTES, "golem_go_to_essence_work")
}

#[mod_api::horizon_part]
impl EntityPart for EssenceCarrier {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(1, stay());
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
    if due {
        let target = work(host, level, entity);
        NOTES.noted(entity, |note| note.target = target);
    }
}

/// Does what it can from where it stands; else answers where to walk.
fn work(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef) -> Option<Pos> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    let golem = body::state(host, entity)?;
    if golem.tallow_job != TallowJob::Alembic {
        return None;
    }
    let at = entity.position(host)?;
    let markers = around(&*host, level, at);
    let view = View {
        golem: &golem,
        at,
        markers: &markers,
        going: NOTES.noted(entity, |note| note.target),
        still: stands_still(host, entity),
    };
    let mut eyes = Eyes {
        game: Game::at(host, level),
        load: golem.carried.as_ref(),
    };
    match plan(&view, &mut eyes) {
        Plan::Nothing => {}
        Plan::Walk(to) => return Some(to),
        Plan::Fill(pos, aspect) => {
            if fill_phial(host, level, entity, pos, aspect).is_some() {
                swim_sound(host, level, at, FILL_VOLUME);
            }
        }
        Plan::Pour(pos, aspect) => {
            if pour(host, level, entity, pos, aspect).is_some() {
                swim_sound(host, level, at, POUR_VOLUME);
            }
        }
        Plan::Put(to) => put(host, level, entity, to),
        Plan::Take { from, slot, count } => take(host, level, entity, from, slot, count),
    }
    None
}

struct Eyes<'a> {
    game: Game<'a>,
    load: Option<&'a CoreStack>,
}

impl Eyes<'_> {
    fn is_loaded(&self, pos: Pos) -> bool {
        self.game.level.is_loaded(&*self.game.host, pos)
    }
}

impl Look for Eyes<'_> {
    fn crucible(&mut self, home: Pos) -> Option<Pos> {
        self.alembic(home)?;
        let side = match self.game.native_block_property(home, "facing")?.as_str() {
            "north" => Side::North,
            "south" => Side::South,
            "west" => Side::West,
            "east" => Side::East,
            _ => return None,
        };
        Some(marker::beside(home, side))
    }

    fn alembic(&mut self, pos: Pos) -> Option<Alembic> {
        if !self.is_loaded(pos) {
            return None;
        }
        alembic::get(&mut self.game, pos)
    }

    fn jar(&mut self, pos: Pos) -> Option<Jar> {
        if !self.is_loaded(pos) {
            return None;
        }
        warded_jar::get(&mut self.game, pos)
    }

    fn fits(&mut self, to: Marked) -> bool {
        let Some(load) = self.load.map(bridge::engine_stack) else {
            return false;
        };
        self.is_loaded(to.pos) && self.game.native_fits(to.pos, game::face(to.side), &load)
    }

    fn slots(&mut self, from: Marked) -> Vec<Option<CoreStack>> {
        let level = self.game.level;
        takeable(self.game.host, level, from)
    }
}

/// None when nothing was filled.
fn fill_phial(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    pos: Pos,
    aspect: Aspect,
) -> Option<()> {
    // Made first: what is taken out must have somewhere to go.
    let filled = host.item_key(&Identifier::parse(FILLED).ok()?)?;
    let mut phial = ItemStack::new(filled, 1)?;
    let data = [(ASPECT.to_string(), aspect.key().to_string())].into();
    bridge::set_custom_data(&mut phial, &data, None);
    let phial = body::core_stack(host, entity, &phial)?;
    if !alembic::take(&mut Game::at(host, level), pos, aspect, DOSE) {
        return None;
    }
    body::update(host, entity, |golem| filled_one(golem, phial))
}

/// A glass phial out of its slot, a filled one into its hands.
fn filled_one(golem: &mut GolemState, phial: CoreStack) {
    let glass = held(golem).cloned().and_then(|held| {
        let left = held.count.saturating_sub(1);
        left_over(held, left)
    });
    golem.set_filter(0, glass);
    match &mut golem.carried {
        Some(load) => load.count += 1,
        none => *none = Some(phial),
    }
}

/// None when nothing was poured.
fn pour(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    pos: Pos,
    aspect: Aspect,
) -> Option<()> {
    let load = body::state(host, entity)?.carried?.count;
    let mut game = Game::at(host, level);
    let contents = warded_jar::get(&mut game, pos)?.contents();
    let doses = doses_into(contents, aspect).min(load);
    let essentia = i32::try_from(doses).ok()? * DOSE;
    if doses == 0 || warded_jar::add(&mut game, pos, aspect, essentia) != 0 {
        return None;
    }
    keep(host, entity, load - doses);
    Some(())
}

fn put(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, to: Marked) {
    let Some(load) = body::state(host, entity).and_then(|golem| golem.carried) else {
        return;
    };
    let rest = Game::at(host, level)
        .native_insert_item(to.pos, game::face(to.side), bridge::engine_stack(&load))
        .map_or(0, |rest| rest.count);
    if rest < load.count {
        keep(host, entity, rest);
        NOTES.used(host, level, entity, to.pos);
    }
}

/// Keeps this many of what it carries.
fn keep(host: &mut dyn ServerHost, entity: EntityRef, count: u32) {
    body::update(host, entity, |golem| {
        golem.carried = golem.carried.take().and_then(|load| left_over(load, count));
    });
}

fn take(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    from: Marked,
    slot: usize,
    count: u32,
) {
    let side = game::face(from.side);
    let count = Game::at(host, level).native_extract_item(from.pos, side, slot, count);
    if count == 0 {
        return;
    }
    let taken = CoreStack::new(EMPTY, count);
    // Once through the engine's stack, for the item's own stack size.
    let sized = body::engine_stack(host, entity, &taken)
        .and_then(|stack| body::core_stack(host, entity, &stack));
    body::update(host, entity, |golem| {
        golem.set_filter(0, Some(sized.unwrap_or(taken)));
    });
    NOTES.used(host, level, entity, from.pos);
}

fn swim_sound(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], volume: f32) {
    let drawn = level.with_random(host, |random| [random.next_float(), random.next_float()]);
    let [a, b] = drawn.unwrap_or([0.5; 2]);
    let (source, pitch) = (SoundSource::Neutral, fill_pitch(a, b));
    level.play_sound(host, FILL_SOUND, at, source, volume, pitch);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use tc::marker::Neighbours;

    /// It stands north of its alembic, which hangs on the crucible south of that.
    const HOME: [f64; 3] = [0.5, 64.0, 0.5];
    const ALEMBIC: Pos = [0, 64, 1];
    const CRUCIBLE: Pos = [0, 64, 2];
    const WEST_ALEMBIC: Pos = [-1, 64, 2];

    #[derive(Default)]
    struct World {
        alembics: Vec<(Pos, Alembic)>,
        jars: Vec<(Pos, Jar)>,
        chests: Vec<(Pos, Vec<Option<CoreStack>>)>,
        full: Vec<Pos>,
    }

    fn find<T: Clone>(all: &[(Pos, T)], pos: Pos) -> Option<T> {
        all.iter()
            .find(|(at, _)| *at == pos)
            .map(|(_, t)| t.clone())
    }

    impl Look for World {
        fn crucible(&mut self, home: Pos) -> Option<Pos> {
            (home == ALEMBIC).then_some(CRUCIBLE)
        }

        fn alembic(&mut self, pos: Pos) -> Option<Alembic> {
            find(&self.alembics, pos)
        }

        fn jar(&mut self, pos: Pos) -> Option<Jar> {
            find(&self.jars, pos)
        }

        fn fits(&mut self, to: Marked) -> bool {
            !self.full.contains(&to.pos)
        }

        fn slots(&mut self, from: Marked) -> Vec<Option<CoreStack>> {
            find(&self.chests, from.pos).unwrap_or_default()
        }
    }

    fn filled(aspect: Aspect, count: u32) -> CoreStack {
        let mut stack = CoreStack::new(FILLED, count);
        let data: Compound = [(ASPECT.into(), Tag::String(aspect.key().into()))].into();
        let patch: Compound = [("minecraft:custom_data".into(), Tag::Compound(data))].into();
        stack.extra = rekkit_hooks::component_text::write(&patch);
        stack
    }

    fn golem(glass: u32, load: Option<CoreStack>) -> GolemState {
        let home = BlockPos(0, 64, 0);
        let mut golem = GolemState::new(GolemKind::Tallow, Core::Basic, home, Side::North);
        golem.tallow_job = TallowJob::Alembic;
        golem.set_filter(0, Some(CoreStack::new(EMPTY, glass)));
        golem.carried = load;
        golem
    }

    /// A marker at `x` with what lies west of it.
    fn marker(x: i32, near: Neighbours) -> Marker {
        let pos = [x, 64, 0];
        Marker {
            pos,
            color: 0,
            near,
        }
    }

    fn by_jar(x: i32) -> Marker {
        let jars = vec![[x, 64, 0]];
        let near = Neighbours {
            jars,
            ..Neighbours::default()
        };
        marker(x + 1, near)
    }

    fn by_chest(x: i32) -> Marker {
        let containers = vec![[x, 64, 0]];
        let near = Neighbours {
            containers,
            ..Neighbours::default()
        };
        marker(x + 1, near)
    }

    fn next(golem: &GolemState, x: f64, markers: &[Marker], world: &mut World) -> Plan {
        let view = View {
            golem,
            at: [x, 64.0, 0.5],
            markers,
            going: None,
            still: true,
        };
        plan(&view, world)
    }

    fn chest_side() -> Side {
        marker::touched([6, 64, 0], [5, 64, 0]).expect("they touch")
    }

    #[test]
    fn the_goals_have_names_the_body_keeps() {
        for name in [stay().name(), go().name()] {
            assert!(name.starts_with("golem_"));
        }
    }

    #[test]
    fn it_reads_the_aspect_of_filled_phials_only() {
        assert_eq!(aspect_in(&filled(Aspect::Fire, 2)), Some(Aspect::Fire));
        assert_eq!(aspect_in(&CoreStack::new(EMPTY, 2)), None);
        assert_eq!(aspect_in(&CoreStack::new(FILLED, 1)), None);
    }

    #[test]
    fn it_fills_from_every_alembic_of_its_crucible_with_a_whole_phial() {
        let mut world = World {
            alembics: vec![
                (ALEMBIC, Alembic::holding(Aspect::Metal, 7)),
                (WEST_ALEMBIC, Alembic::holding(Aspect::Metal, 8)),
            ],
            ..World::default()
        };
        let fill = Plan::Fill(WEST_ALEMBIC, Aspect::Metal);
        assert_eq!(next(&golem(3, None), HOME[0], &[], &mut world), fill);
        let more = golem(3, Some(filled(Aspect::Metal, 15)));
        assert_eq!(next(&more, HOME[0], &[], &mut world), fill);
        for other in [
            golem(0, None),
            golem(3, Some(filled(Aspect::Fire, 1))),
            golem(3, Some(filled(Aspect::Metal, 16))),
        ] {
            assert_eq!(next(&other, HOME[0], &[], &mut world), Plan::Nothing);
        }
        // Out of reach of its alembic.
        assert_eq!(next(&golem(3, None), 4.5, &[], &mut world), Plan::Nothing);
    }

    #[test]
    fn at_a_crucible_or_on_its_way_it_fills_nothing() {
        let mut world = World {
            alembics: vec![(ALEMBIC, Alembic::holding(Aspect::Fire, 16))],
            ..World::default()
        };
        let golem = golem(3, None);
        let view = View {
            golem: &golem,
            at: HOME,
            markers: &[],
            going: None,
            still: false,
        };
        assert_eq!(plan(&view, &mut world), Plan::Nothing);
        let mut other = golem.clone();
        other.tallow_job = TallowJob::Crucible;
        assert_eq!(next(&other, HOME[0], &[], &mut world), Plan::Nothing);
    }

    #[test]
    fn a_strong_golem_carries_and_holds_twice_as_many() {
        let mut strong = golem(0, Some(filled(Aspect::Fire, 16)));
        strong.core = Core::Strength;
        strong.set_filter(0, Some(CoreStack::new(EMPTY, 64)));
        assert_eq!(held(&strong).map(|glass| glass.count), Some(32));
        assert_eq!(strong.carry_space(), 16);
        let mut plain = golem(64, None);
        assert_eq!(held(&plain).map(|glass| glass.count), Some(16));
        filled_one(&mut plain, filled(Aspect::Fire, 1));
        filled_one(&mut plain, filled(Aspect::Fire, 1));
        assert_eq!(held(&plain).map(|glass| glass.count), Some(14));
        assert_eq!(plain.carried, Some(filled(Aspect::Fire, 2)));
    }

    #[test]
    fn its_last_glass_phial_leaves_the_slot_empty() {
        let mut golem = golem(1, None);
        filled_one(&mut golem, filled(Aspect::Fire, 1));
        assert_eq!(held(&golem), None);
    }

    #[test]
    fn a_jar_with_the_aspect_comes_before_a_nearer_empty_one() {
        let markers = [by_jar(5), by_jar(9), by_jar(12)];
        let mut world = World {
            jars: vec![
                ([5, 64, 0], Jar::default()),
                ([9, 64, 0], Jar::holding(Aspect::Fire, 56)),
                ([12, 64, 0], Jar::holding(Aspect::Rock, 8)),
            ],
            ..World::default()
        };
        let load = golem(0, Some(filled(Aspect::Fire, 2)));
        let walk = |x| Plan::Walk([x, 64, 0]);
        assert_eq!(next(&load, HOME[0], &markers, &mut world), walk(9));
        // 57 leaves no room for a whole phial.
        world.jars[1].1 = Jar::holding(Aspect::Fire, 57);
        assert_eq!(next(&load, HOME[0], &markers, &mut world), walk(5));
        let pour = Plan::Pour([5, 64, 0], Aspect::Fire);
        assert_eq!(next(&load, 4.5, &markers, &mut world), pour);
    }

    #[test]
    fn a_jar_takes_whole_phials_only() {
        assert_eq!(doses_into(None, Aspect::Fire), 8);
        assert_eq!(doses_into(Some((Aspect::Fire, 41)), Aspect::Fire), 2);
        assert_eq!(doses_into(Some((Aspect::Fire, 57)), Aspect::Fire), 0);
        assert_eq!(doses_into(Some((Aspect::Rock, 8)), Aspect::Fire), 0);
    }

    #[test]
    fn a_jar_comes_before_a_container_and_a_marker_of_another_colour_is_not_for_it() {
        let markers = [by_chest(5), by_jar(9)];
        let mut world = World {
            jars: vec![([9, 64, 0], Jar::default())],
            ..World::default()
        };
        let mut load = golem(0, Some(filled(Aspect::Fire, 1)));
        let jar = Plan::Walk([9, 64, 0]);
        assert_eq!(next(&load, 4.5, &markers, &mut world), jar);
        load.color = 3;
        assert_eq!(next(&load, 4.5, &markers, &mut world), Plan::Nothing);
    }

    #[test]
    fn without_a_jar_it_puts_its_load_in_a_container_with_room() {
        let markers = [by_chest(5)];
        let mut world = World::default();
        let load = golem(2, Some(filled(Aspect::Fire, 1)));
        let chest = [5, 64, 0];
        let put = Plan::Put(Marked {
            pos: chest,
            side: chest_side(),
        });
        let walk = Plan::Walk(chest);
        assert_eq!(next(&load, HOME[0], &markers, &mut world), walk);
        assert_eq!(next(&load, 4.5, &markers, &mut world), put);
        world.full.push(chest);
        assert_eq!(next(&load, 4.5, &markers, &mut world), Plan::Nothing);
    }

    #[test]
    fn it_fetches_glass_phials_only_with_an_empty_slot_and_as_many_as_it_carries() {
        let markers = [by_chest(5)];
        let chest = [5, 64, 0];
        let stacks = vec![
            Some(filled(Aspect::Fire, 3)),
            Some(CoreStack::new(EMPTY, 40)),
        ];
        let mut world = World {
            chests: vec![(chest, stacks)],
            ..World::default()
        };
        let empty = golem(0, None);
        let walk = Plan::Walk(chest);
        assert_eq!(next(&empty, HOME[0], &markers, &mut world), walk);
        let take = Plan::Take {
            from: Marked {
                pos: chest,
                side: chest_side(),
            },
            slot: 1,
            count: 16,
        };
        assert_eq!(next(&empty, 4.5, &markers, &mut world), take);
        assert_eq!(
            next(&golem(1, None), 4.5, &markers, &mut world),
            Plan::Nothing
        );
        world.chests.clear();
        assert_eq!(next(&empty, 4.5, &markers, &mut world), Plan::Nothing);
    }
}
