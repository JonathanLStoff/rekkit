//! The tallow golem's work at a crucible: it fills its bucket with marked water and pours it in.
//!
//! The tick takes water and pours; the goal only walks. What to do next is [`plan`], which asks nothing of the
//! engine. The job is chosen when the golem is placed (`body`); one that works at an alembic is left alone here.

use super::body;
use super::errand::{Errand, GoTo, Notes, home_container, stands_still};
use crate::glue::blocks::{crucible, marker::around};
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::{Game, game};
use tc::crucible::{BUCKET, Crucible, FILL_SOUND, WATER_BUCKET, fill_pitch};
use tc::golems::state::{Accessory, Core, GolemKind, GolemState, TallowJob};
use tc::marker::{self, Marked, Marker, Pos};

const WATER: &str = "minecraft:water";
const AIR: &str = "minecraft:air";
/// What a bucket takes out of a tank, in mB.
const BUCKET_MB: u32 = 1000;

/// Ticks until it looks again at a crucible it found full.
const FULL_TICKS: u32 = 20;
/// How near it stands to the middle of its crucible to pour, squared.
const POUR_SQ: f64 = 6.0;
const POUR_VOLUME: f32 = 0.25;

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(&body::entity_id(GolemKind::Tallow), WaterCarrier);
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    NOTES.left(event);
    FULL.left(event);
}

// Between the tick and the goal.

static NOTES: Notes<Errand> = Notes::new();
/// Ticks left until a golem looks at its full crucible again.
static FULL: Notes<u32> = Notes::new();

// What to do.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Nothing,
    Walk(Pos),
    /// Fill the bucket here.
    Take(Marked),
    /// Pour it into the crucible here.
    Pour(Pos),
}

fn holds(golem: &GolemState, item: &str) -> bool {
    let slot = golem.filter().first();
    slot.is_some_and(|held| held.as_ref().is_some_and(|stack| stack.item_id == item))
}

/// The next thing for a golem at `at`. `markers` have only water that is there now; `going` is where it walks to,
/// which it keeps to while the water lasts; one that is not `still` neither takes nor pours.
fn plan(
    golem: &GolemState,
    at: [f64; 3],
    markers: &[Marker],
    going: Option<Pos>,
    still: bool,
) -> Plan {
    if golem.tallow_job != TallowJob::Crucible {
        return Plan::Nothing;
    }
    if holds(golem, WATER_BUCKET) {
        let home = home_container(golem);
        let pours = still && marker::middle_sq(at, home) <= POUR_SQ;
        return if pours {
            Plan::Pour(home)
        } else {
            Plan::Nothing
        };
    }
    if !holds(golem, BUCKET) {
        return Plan::Nothing;
    }
    if still && let Some(water) = marker::water_beside(markers, at, golem.color) {
        return Plan::Take(water);
    }
    if let Some(going) = going
        && markers.iter().any(|m| m.near.water.contains(&going))
    {
        return Plan::Walk(going);
    }
    let perceptive = golem.core == Core::Perception;
    let range = marker::walk_range(perceptive, golem.accessories.has(Accessory::Spectacles));
    marker::nearest_water(markers, at, golem.color, range).map_or(Plan::Nothing, Plan::Walk)
}

// Each tick.

struct WaterCarrier;

#[mod_api::horizon_part]
impl EntityPart for WaterCarrier {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(3, GoTo::new(&NOTES, "golem_go_to_water"));
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        FULL.noted(entity, |ticks| *ticks = ticks.saturating_sub(1));
        let due = NOTES.due(host, entity);
        if due {
            let target = work(host, entity);
            NOTES.noted(entity, |note| note.target = target);
        }
    }
}

/// Takes or pours if it can; else answers where to walk.
fn work(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Pos> {
    if entity.is_alive(host) != Some(true) {
        return None;
    }
    let level = entity.level(host)?;
    let at = entity.position(host)?;
    let golem = body::state(host, entity)?;
    let fetches = golem.tallow_job == TallowJob::Crucible && holds(&golem, BUCKET);
    let markers = if fetches {
        let near = around(&*host, level, at);
        with_water(host, level, near)
    } else {
        Vec::new()
    };
    let going = NOTES.noted(entity, |note| note.target);
    match plan(&golem, at, &markers, going, stands_still(host, entity)) {
        Plan::Nothing => {}
        Plan::Walk(to) => return Some(to),
        Plan::Take(water) => {
            if take(&mut Game::at(host, level), water) {
                hold(host, entity, WATER_BUCKET);
            }
        }
        Plan::Pour(home) => pour(host, level, entity, home, at),
    }
    None
}

/// The markers with only the water that is still there.
fn with_water(host: &mut dyn ServerHost, level: LevelRef, mut markers: Vec<Marker>) -> Vec<Marker> {
    let mut game = Game::at(host, level);
    for marker in &mut markers {
        let place = marker.pos;
        marker.near.water.retain(|pos| {
            let side = marker::touched(place, *pos);
            side.is_some_and(|side| has_water(&mut game, Marked { pos: *pos, side }))
        });
    }
    markers
}

fn has_water(game: &mut Game, water: Marked) -> bool {
    game.level.is_loaded(&*game.host, water.pos)
        && (is_source(game, water.pos) || drain(game, water, false))
}

fn is_source(game: &Game, pos: Pos) -> bool {
    game.native_block(pos) == WATER
        && game.native_block_property(pos, "level").as_deref() == Some("0")
}

/// One bucket out of the source block or the tank there.
fn take(game: &mut Game, water: Marked) -> bool {
    if is_source(game, water.pos) {
        game.set_block(water.pos, AIR)
    } else {
        drain(game, water, true)
    }
}

/// Whether a tank there gives a whole bucket of water; with `commit` it is taken. The side with the marker comes
/// first, then the tanks of no side.
fn drain(game: &mut Game, water: Marked, commit: bool) -> bool {
    let level = game.level;
    for face in [Some(game::face(water.side)), None] {
        let Some(tanks) = level.capability(game.host, &FLUIDS, water.pos, face) else {
            continue;
        };
        for tank in 0..tanks.size(game.host) {
            let Some(held) = tanks.resource(game.host, tank) else {
                continue;
            };
            let key = held.fluid().key();
            if key.is_none_or(|key| key.id(&*game.host) != WATER) {
                continue;
            }
            let mut whole = false;
            let _ = game.host.transaction(|host, tx| {
                whole = tanks.extract(host, tx, tank, &held, BUCKET_MB) == BUCKET_MB;
                if whole && commit { Ok(()) } else { Err(()) }
            });
            if whole {
                return true;
            }
        }
    }
    false
}

fn pour(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, home: Pos, at: [f64; 3]) {
    if FULL.noted(entity, |ticks| *ticks > 0) {
        return;
    }
    match crucible::edit(&mut Game::at(host, level), home, Crucible::pour_bucket) {
        None => {}
        Some(false) => FULL.noted(entity, |ticks| *ticks = FULL_TICKS),
        Some(true) => {
            hold(host, entity, BUCKET);
            let drawn =
                level.with_random(host, |random| [random.next_float(), random.next_float()]);
            let [a, b] = drawn.unwrap_or([0.5; 2]);
            let (source, pitch) = (SoundSource::Neutral, fill_pitch(a, b));
            level.play_sound(host, FILL_SOUND, at, source, POUR_VOLUME, pitch);
        }
    }
}

/// Puts one of `item` in its slot in place of what was there.
fn hold(host: &mut dyn ServerHost, entity: EntityRef, item: &str) {
    let stack = CoreStack::new(item, 1);
    // Once through the engine's stack, for the item's own stack size.
    let sized = body::engine_stack(host, entity, &stack)
        .and_then(|stack| body::core_stack(host, entity, &stack));
    body::update(host, entity, |golem| {
        golem.set_filter(0, Some(sized.unwrap_or(stack)));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction as Side;
    use tc::marker::Neighbours;

    /// Its home is north of the crucible.
    const HOME: [f64; 3] = [0.5, 64.0, 0.5];
    const CRUCIBLE: Pos = [0, 64, 1];

    fn golem(held: Option<&str>) -> GolemState {
        let home = BlockPos(0, 64, 0);
        let mut golem = GolemState::new(GolemKind::Tallow, Core::Basic, home, Side::North);
        golem.set_filter(0, held.map(|id| CoreStack::new(id, 1)));
        golem
    }

    /// Water in the floor at `x`, with a marker south of it.
    fn water(x: i32, color: u8) -> Marker {
        let near = Neighbours {
            water: vec![[x, 63, 0]],
            ..Neighbours::default()
        };
        let pos = [x, 63, 1];
        Marker { pos, color, near }
    }

    fn beside(x: i32) -> [f64; 3] {
        [f64::from(x) - 0.5, 64.0, 0.5]
    }

    #[test]
    fn without_a_bucket_it_does_nothing() {
        let markers = [water(5, 0)];
        for held in [None, Some("minecraft:glass_bottle")] {
            assert_eq!(
                plan(&golem(held), HOME, &markers, None, true),
                Plan::Nothing
            );
        }
    }

    #[test]
    fn at_an_alembic_it_leaves_water_alone() {
        for held in [BUCKET, WATER_BUCKET] {
            let mut golem = golem(Some(held));
            golem.tallow_job = TallowJob::Alembic;
            assert_eq!(
                plan(&golem, beside(1), &[water(1, 0)], None, true),
                Plan::Nothing
            );
        }
    }

    #[test]
    fn an_empty_bucket_goes_to_the_nearest_water() {
        let golem = golem(Some(BUCKET));
        let markers = [water(9, 0), water(5, 0)];
        let near = Plan::Walk([5, 63, 0]);
        assert_eq!(plan(&golem, HOME, &markers, None, true), near);
        // It keeps to its way, until that water is gone.
        let going = Some([9, 63, 0]);
        assert_eq!(
            plan(&golem, HOME, &markers, going, false),
            Plan::Walk([9, 63, 0])
        );
        assert_eq!(plan(&golem, HOME, &markers[1..], going, false), near);
        assert_eq!(plan(&golem, HOME, &[], going, false), Plan::Nothing);
    }

    #[test]
    fn it_fills_the_bucket_standing_beside_the_water() {
        let golem = golem(Some(BUCKET));
        let markers = [water(5, 0)];
        let taken = plan(&golem, beside(5), &markers, None, true);
        assert!(matches!(taken, Plan::Take(water) if water.pos == [5, 63, 0]));
        let walking = plan(&golem, beside(5), &markers, None, false);
        assert_eq!(walking, Plan::Walk([5, 63, 0]));
    }

    #[test]
    fn a_colored_golem_keeps_to_its_color() {
        let mut golem = golem(Some(BUCKET));
        golem.color = 3;
        assert_eq!(
            plan(&golem, HOME, &[water(5, 0)], None, true),
            Plan::Nothing
        );
        let markers = [water(5, 0), water(9, 3)];
        assert_eq!(
            plan(&golem, HOME, &markers, None, true),
            Plan::Walk([9, 63, 0])
        );
    }

    #[test]
    fn perception_reaches_further_water() {
        let mut golem = golem(Some(BUCKET));
        let markers = [water(28, 0)];
        assert_eq!(plan(&golem, HOME, &markers, None, true), Plan::Nothing);
        golem.core = Core::Perception;
        assert_eq!(
            plan(&golem, HOME, &markers, None, true),
            Plan::Walk([28, 63, 0])
        );
    }

    #[test]
    fn a_full_bucket_is_poured_at_home_only() {
        let golem = golem(Some(WATER_BUCKET));
        let markers = [water(5, 0)];
        assert_eq!(
            plan(&golem, HOME, &markers, None, true),
            Plan::Pour(CRUCIBLE)
        );
        assert_eq!(plan(&golem, HOME, &markers, None, false), Plan::Nothing);
        assert_eq!(plan(&golem, beside(5), &markers, None, true), Plan::Nothing);
    }

    #[test]
    fn a_full_crucible_keeps_the_water_in_the_bucket() {
        let mut crucible = Crucible::default();
        assert!(crucible.pour_bucket());
        assert!(crucible.is_full());
        assert!(!crucible.pour_bucket());
    }
}
