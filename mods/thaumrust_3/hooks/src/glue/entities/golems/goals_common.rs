//! What every golem does beside its work: walks home, opens doors, backs away from a creeper about to
//! explode, swims, looks around, and is heard walking.
//!
//! For the files with a golem's own work:
//! - Add goals in an `EntityPart` of your own, at priorities 1 to 4: all of [`Order`] but swimming and fleeing
//!   comes after them. Name them `golem_..` (see `body`).
//! - [`Trip`] goes to a place and gives up when it gets nowhere; step it every tick
//!   (`requires_update_every_tick`). `errand` has the goal that walks to a marked block.
//! - Doors need nothing: a golem opens those in its way, whatever goal moves it.
//!
//! A goal cannot write the world or read an attachment, so [`Common`]'s tick leaves what the goals need in
//! [`NOTES`].

use super::body;
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::golems::state::GolemKind;

/// Closer than this to the middle of its home block (squared), a golem is home.
const HOME_SQ: f64 = 1.5;
/// Ticks a golem that gave up walks at random before it tries again.
const STRAY_TICKS: u32 = 20;

/// How far a creeper frightens, sideways and up, from the golem's box.
const FEAR: [f64; 3] = [5.0, 3.0, 5.0];
const LOOK_FOR_CREEPERS: u32 = 3;
/// A creeper gives up its fuse when its target is further than this, squared.
const FUSE_SQ: f64 = 49.0;
/// How far a golem flees, sideways and up or down.
const FLEE: [i32; 2] = [16, 7];
const FLEE_TRIES: u32 = 10;
/// Speed factors, with the creeper nearer and further than 7 blocks.
const FLEE_SPEED: [f64; 2] = [1.25, 1.125];

const DOORS: &str = "minecraft:mob_interactable_doors";
const GATES: &str = "minecraft:fence_gates";
const DOOR_REACH_SQ: f64 = 2.25;
const DOOR_TICKS: u32 = 20;

pub fn register(r: &mut dyn Registrar) {
    for kind in GolemKind::ALL {
        r.entity_part(&body::entity_id(kind), Common(kind));
    }
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if body::kind_of(event.kind).is_some() {
        notes().remove(&event.entity);
    }
}

// Between the tick and the goals.

#[derive(Clone, Default)]
struct Note {
    age: u32,
    home: Option<[i32; 3]>,
    /// Where a creeper about to explode stands.
    creeper: Option<[f64; 3]>,
    fleeing: bool,
    door: Option<OpenDoor>,
    steps: Steps,
}

static NOTES: Mutex<BTreeMap<u32, Note>> = Mutex::new(BTreeMap::new());

fn notes() -> MutexGuard<'static, BTreeMap<u32, Note>> {
    NOTES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn note(entity: EntityRef) -> Note {
    notes().get(&entity.id()).cloned().unwrap_or_default()
}

/// The block a golem calls home, as its goals may ask. None before its first tick.
pub fn home(cx: &GoalContext<'_>) -> Option<[i32; 3]> {
    note(cx.mob().entity()).home
}

/// The priorities of the shared goals, lower first.
#[derive(Debug, PartialEq, Eq)]
struct Order {
    /// None: it does not fear creepers.
    flee: Option<i32>,
    swim: i32,
    home: i32,
    watch: i32,
    idle: i32,
}

fn order(kind: GolemKind) -> Order {
    let usual = Order {
        flee: Some(0),
        swim: 0,
        home: 5,
        watch: 7,
        idle: 8,
    };
    match kind {
        GolemKind::Stone | GolemKind::AdvancedStone => Order {
            flee: None,
            ..usual
        },
        GolemKind::Straw => Order { home: 6, ..usual },
        // As with its longer list of work, which it has at an alembic.
        GolemKind::Tallow => Order {
            home: 10,
            watch: 11,
            idle: 12,
            ..usual
        },
        GolemKind::IronGuardian => Order {
            swim: 1,
            idle: 7,
            ..usual
        },
        _ => usual,
    }
}

struct Common(GolemKind);

#[mod_api::horizon_part]
impl EntityPart for Common {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        let order = order(self.0);
        if let Some(priority) = order.flee {
            goals.add_goal(priority, FleeCreeper::default());
        }
        goals.add_goal(order.swim, Swim);
        goals.add_goal(order.home, ReturnHome::default());
        let range = if self.0.is_guardian() { 8.0 } else { 6.0 };
        goals.add_goal(order.watch, WatchPlayer::new(range));
        goals.add_goal(order.idle, LookAround::default());
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity, order(self.0).flee.is_some());
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef, fears_creepers: bool) {
    let (Some(level), Some(at), Some(mob)) =
        (entity.level(host), entity.position(host), host.mob(entity))
    else {
        return;
    };
    if entity.is_alive(host) != Some(true) {
        return;
    }
    // Asked each tick: a merge of its data makes the mob's navigation anew.
    if mob.can_open_doors(host) == Some(false) {
        mob.set_can_open_doors(host, true);
    }
    if mob.can_pass_doors(host) == Some(false) {
        mob.set_can_pass_doors(host, true);
    }
    if mob.can_float(host) == Some(false) {
        mob.set_can_float(host, true);
    }

    let mut now = note(entity);
    now.age = now.age.wrapping_add(1);
    now.home = body::state(host, entity).map(|golem| [golem.home.0, golem.home.1, golem.home.2]);
    if fears_creepers && now.age.is_multiple_of(LOOK_FOR_CREEPERS) {
        now.creeper = swelling_creeper(host, level, entity);
    }
    if now.fleeing
        && let Some(creeper) = now.creeper
    {
        let near = distance_sq(at, creeper) < FUSE_SQ;
        mob.set_navigation_speed(host, FLEE_SPEED[usize::from(!near)]);
    }
    now.door = match now.door.take() {
        Some(door) => door.tick(host, level, at),
        None => OpenDoor::in_the_way(host, level, mob, at),
    };
    step_sound(host, level, entity, at, &mut now.steps);
    notes().insert(entity.id(), now);
}

// Places.

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

fn middle(cell: [i32; 3]) -> [f64; 3] {
    cell.map(|v| f64::from(v) + 0.5)
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

/// A whole number from -most to most.
fn random_offset(cx: &mut GoalContext<'_>, most: i32) -> i32 {
    let drawn = cx.random().next_int_bound(2 * most + 1);
    drawn.map_or(0, |drawn| drawn - most)
}

// Walking.

/// Whether a walk gets anywhere: a way never enters a block twice, so only a block not yet entered counts.
#[derive(Default)]
struct Progress {
    entered: BTreeSet<[i32; 3]>,
    ticks_since: u32,
}

impl Progress {
    /// Ticks without a new block until the walk is given up.
    const PATIENCE: u32 = 100;

    /// One tick in this block; false once patience is over.
    fn goes_on(&mut self, cell: [i32; 3]) -> bool {
        if self.entered.insert(cell) {
            self.ticks_since = 0;
        } else {
            self.ticks_since += 1;
        }
        self.ticks_since < Self::PATIENCE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walking {
    Going,
    Arrived,
    /// It gets no nearer: leave this target.
    GaveUp,
}

/// A walk to a place, by the engine's own way finding.
pub struct Walk {
    to: [f64; 3],
    near_sq: f64,
    speed: f64,
    progress: Progress,
    ticks: u32,
}

impl Walk {
    /// Ways are found only so far and end early behind a closed door, so the way is asked for again.
    const ASK_AGAIN: u32 = 20;

    /// Sets out for `to`; it has arrived when closer than the root of `near_sq`. `speed` is a factor on the
    /// golem's own. None if there is no way at all.
    pub fn begin(cx: &mut GoalContext<'_>, to: [f64; 3], near_sq: f64, speed: f64) -> Option<Self> {
        cx.move_to(to, speed).then(|| Self {
            to,
            near_sq,
            speed,
            progress: Progress::default(),
            ticks: 0,
        })
    }

    /// One tick of the walk. Ends the golem's way itself when it is over.
    pub fn step(&mut self, cx: &mut GoalContext<'_>) -> Walking {
        let Some(at) = cx.mob().entity().position(cx.host()) else {
            return Walking::GaveUp;
        };
        if distance_sq(at, self.to) < self.near_sq {
            cx.stop_navigation();
            return Walking::Arrived;
        }
        if !self.progress.goes_on(cell(at)) {
            cx.stop_navigation();
            return Walking::GaveUp;
        }
        self.ticks += 1;
        if self.ticks.is_multiple_of(Self::ASK_AGAIN) {
            cx.move_to(self.to, self.speed);
        }
        Walking::Going
    }
}

/// A golem's walk to its work, and the random steps after it gave up.
#[derive(Default)]
pub struct Trip {
    walk: Option<Walk>,
    /// Ticks left of the random steps after giving up.
    stray: u32,
}

impl Trip {
    /// Sets out for `to`, which is reached when closer than the root of `near_sq`.
    pub fn begin(cx: &mut GoalContext<'_>, to: [f64; 3], near_sq: f64) -> Self {
        Self {
            walk: Walk::begin(cx, to, near_sq, 1.0),
            stray: 0,
        }
    }

    pub fn goes_on(&self) -> bool {
        self.walk.is_some() || self.stray > 0
    }

    /// One tick. None when it does not walk.
    pub fn step(&mut self, cx: &mut GoalContext<'_>) -> Option<Walking> {
        self.stray = self.stray.saturating_sub(1);
        let walking = self.walk.as_mut().map(|walk| walk.step(cx));
        match walking {
            Some(Walking::Arrived) => self.arrive(),
            Some(Walking::GaveUp) => self.give_up(cx),
            Some(Walking::Going) | None => {}
        }
        walking
    }

    /// It is near enough.
    pub fn arrive(&mut self) {
        self.walk = None;
    }

    /// A few steps at random, to come free of what held it.
    fn give_up(&mut self, cx: &mut GoalContext<'_>) {
        self.walk = None;
        self.stray = STRAY_TICKS;
        if let Some(at) = cx.mob().entity().position(cx.host()) {
            let by = [2, 1, 2].map(|most| random_offset(cx, most));
            let cell = cell(at);
            let to = middle([cell[0] + by[0], cell[1] + by[1], cell[2] + by[2]]);
            cx.move_to(to, 1.0);
        }
    }
}

#[derive(Default)]
struct ReturnHome(Trip);

fn is_home(at: [f64; 3], home: [i32; 3]) -> bool {
    distance_sq(at, middle(home)) < HOME_SQ
}

impl Goal for ReturnHome {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let at = cx.mob().entity().position(cx.host());
        matches!((home(cx), at), (Some(home), Some(at)) if !is_home(at, home))
    }

    fn can_continue(&mut self, _: &mut GoalContext<'_>) -> bool {
        self.0.goes_on()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.0 = home(cx)
            .map(|home| Trip::begin(cx, middle(home), HOME_SQ))
            .unwrap_or_default();
        if !self.0.goes_on() {
            self.0.give_up(cx);
        }
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        self.0.step(cx);
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        *self = Self::default();
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_return_home"
    }
}

// Creepers.

/// Where the first creeper around stands, if its fuse burns and the golem sees it.
fn swelling_creeper(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
) -> Option<[f64; 3]> {
    let [mut min, mut max] = entity.bounding_box(host)?;
    for axis in 0..3 {
        min[axis] -= FEAR[axis];
        max[axis] += FEAR[axis];
    }
    let creeper = level
        .entities_in(host, min, max)?
        .into_iter()
        .find(|near| {
            let kind = near.kind(host);
            kind.is_some_and(|kind| kind.id(host) == "minecraft:creeper")
        })?;
    let sees = host.living(entity)?.has_line_of_sight(host, creeper) == Some(true);
    (sees && is_swelling(host, creeper)).then(|| creeper.position(host))?
}

/// The engine tells no creeper's fuse, so this asks what lights it: a flint and steel, or its goal `Swell`
/// running with the target in reach and in sight.
fn is_swelling(host: &mut dyn ServerHost, creeper: EntityRef) -> bool {
    let lit = creeper.nbt(host).and_then(|nbt| {
        let lit = nbt.get(&"ignited".into())?;
        Some(matches!(lit, Tag::Byte(lit) if *lit != 0))
    });
    if lit == Some(true) {
        return true;
    }
    let Some(mob) = host.mob(creeper) else {
        return false;
    };
    let goals = mob.goals(host).unwrap_or_default();
    if !goals
        .iter()
        .any(|goal| goal.running && goal.id.eq_ignore_ascii_case("swell"))
    {
        return false;
    }
    let Some(target) = mob.target(host).map(|target| target.entity()) else {
        return false;
    };
    let (Some(from), Some(to)) = (creeper.position(host), target.position(host)) else {
        return false;
    };
    let sees = host
        .living(creeper)
        .and_then(|creeper| creeper.has_line_of_sight(host, target));
    distance_sq(from, to) <= FUSE_SQ && sees == Some(true)
}

/// Whether `spot` leads away from the creeper: on the golem's side of it, and no nearer to it than now.
fn leads_away(at: [f64; 3], creeper: [f64; 3], spot: [f64; 3]) -> bool {
    let ahead = (spot[0] - at[0]) * (at[0] - creeper[0]) + (spot[2] - at[2]) * (at[2] - creeper[2]);
    ahead > 0.0 && distance_sq(spot, creeper) >= distance_sq(at, creeper)
}

/// The jump that starts the flight towards `spot`.
fn leap(at: [f64; 3], spot: [f64; 3], motion: [f64; 3]) -> [f64; 3] {
    let away = [spot[0] - at[0], spot[2] - at[2]];
    let length = away[0].hypot(away[1]).max(1e-6);
    let push = |motion: f64, away: f64| motion * 1.2 + away / length * 0.8;
    [push(motion[0], away[0]), 0.3, push(motion[2], away[1])]
}

#[derive(Default)]
struct FleeCreeper {
    spot: Option<[f64; 3]>,
    walk: Option<Walk>,
}

impl FleeCreeper {
    /// A random place to stand on, away from the creeper.
    fn find(cx: &mut GoalContext<'_>, at: [f64; 3], creeper: [f64; 3]) -> Option<[f64; 3]> {
        let level = cx.mob().entity().level(cx.host())?;
        let [wide, tall] = FLEE;
        let from = cell(at);
        for _ in 0..FLEE_TRIES {
            let (x, z) = (random_offset(cx, wide), random_offset(cx, wide));
            let top = from[1] + random_offset(cx, tall);
            let host = cx.host();
            let stands = |y: &i32| {
                let (feet, floor) = ([from[0] + x, *y, from[2] + z], *y - 1);
                let floor = [feet[0], floor, feet[2]];
                level.block_face_sturdy(host, floor, BlockFace::Up, SupportType::Full) == Some(true)
                    && level.is_redstone_conductor(host, feet) == Some(false)
            };
            let Some(y) = (from[1] - tall..=top).rev().find(stands) else {
                continue;
            };
            let spot = middle([from[0] + x, y, from[2] + z]);
            if leads_away(at, creeper, spot) {
                return Some(spot);
            }
        }
        None
    }

    fn mark(cx: &GoalContext<'_>, fleeing: bool) {
        if let Some(note) = notes().get_mut(&cx.mob().entity().id()) {
            note.fleeing = fleeing;
        }
    }
}

impl Goal for FleeCreeper {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let entity = cx.mob().entity();
        let (Some(creeper), Some(at)) = (note(entity).creeper, entity.position(cx.host())) else {
            return false;
        };
        self.spot = Self::find(cx, at, creeper);
        self.spot.is_some()
    }

    fn can_continue(&mut self, _: &mut GoalContext<'_>) -> bool {
        self.walk.is_some()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        let at = cx.mob().entity().position(cx.host());
        let (Some(spot), Some(at)) = (self.spot.take(), at) else {
            return;
        };
        self.walk = Walk::begin(cx, spot, HOME_SQ, FLEE_SPEED[0]);
        if self.walk.is_some() {
            let motion = leap(at, spot, cx.delta_movement());
            cx.set_delta_movement(motion);
            Self::mark(cx, true);
        }
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let over = |walk: &mut Walk| walk.step(cx) != Walking::Going;
        if self.walk.as_mut().is_some_and(over) {
            self.walk = None;
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        self.walk = None;
        cx.stop_navigation();
        Self::mark(cx, false);
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_flee_creeper"
    }
}

// Water, and looking about.

struct Swim;

impl Goal for Swim {
    fn flags(&self) -> GoalFlags {
        GoalFlags::JUMP
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let entity = cx.mob().entity();
        entity.is_in_water(cx.host()) == Some(true) || entity.is_in_lava(cx.host()) == Some(true)
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if cx.random().next_float() < 0.8 {
            cx.jump();
        }
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_swim"
    }
}

/// How likely a golem starts to look at a player or about, each time it is asked.
const LOOK_CHANCE: f32 = 0.02;

/// `least` ticks and up to as many again.
fn look_ticks(cx: &mut GoalContext<'_>, least: i32) -> u32 {
    let more = cx.random().next_int_bound(least).unwrap_or(0);
    (least + more).unsigned_abs()
}

struct WatchPlayer {
    range_sq: f64,
    player: Option<EntityRef>,
    left: u32,
}

impl WatchPlayer {
    fn new(range: f64) -> Self {
        Self {
            range_sq: range * range,
            player: None,
            left: 0,
        }
    }

    fn nearest(&self, cx: &GoalContext<'_>) -> Option<EntityRef> {
        let (host, own) = (cx.host(), cx.mob().entity());
        let at = own.position(host)?;
        let players = own.level(host)?.online_players(host)?;
        let near = players.into_iter().filter_map(|player| {
            let away = distance_sq(at, player.entity().position(host)?);
            (away <= self.range_sq).then_some((away, player.entity()))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, player)| player)
    }
}

impl Goal for WatchPlayer {
    fn flags(&self) -> GoalFlags {
        GoalFlags::LOOK
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        if cx.random().next_float() >= LOOK_CHANCE {
            return false;
        }
        self.player = self.nearest(cx);
        self.player.is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        let host = cx.host();
        let at = cx.mob().entity().position(host);
        let player = self.player.filter(|p| p.is_alive(host) == Some(true));
        let player = player.and_then(|player| player.position(host));
        self.left > 0
            && matches!((at, player), (Some(at), Some(to)) if distance_sq(at, to) <= self.range_sq)
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.left = look_ticks(cx, 40);
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        self.left = self.left.saturating_sub(1);
        let eyes = self
            .player
            .and_then(|player| player.eye_position(cx.host()));
        if let Some(eyes) = eyes {
            cx.look_at(eyes);
        }
    }

    fn stop(&mut self, _: &mut GoalContext<'_>) {
        self.player = None;
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_watch_player"
    }
}

#[derive(Default)]
struct LookAround {
    towards: [f64; 2],
    left: u32,
}

impl Goal for LookAround {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        cx.random().next_float() < LOOK_CHANCE
    }

    fn can_continue(&mut self, _: &mut GoalContext<'_>) -> bool {
        self.left > 0
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        let turn = f64::from(cx.random().next_float()) * std::f64::consts::TAU;
        self.towards = [turn.cos(), turn.sin()];
        self.left = look_ticks(cx, 20);
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        self.left = self.left.saturating_sub(1);
        if let Some([x, y, z]) = cx.mob().entity().eye_position(cx.host()) {
            cx.look_at([x + self.towards[0], y, z + self.towards[1]]);
        }
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_look_around"
    }
}

// Doors.

/// A door or gate the golem opened and will close behind it.
#[derive(Clone, Debug, PartialEq)]
struct OpenDoor {
    pos: [i32; 3],
    /// From the golem to the door's middle when it opened it.
    from: [f64; 2],
    left: u32,
}

/// The blocks a door in the way can be in: the one it heads for, the one just ahead, and its own.
fn door_cells(at: [f64; 3], heads_for: [f64; 3]) -> Vec<[i32; 3]> {
    let way = [heads_for[0] - at[0], heads_for[2] - at[2]];
    let length = way[0].hypot(way[1]);
    let mut cells = Vec::new();
    if length > 1e-6 {
        let ahead = [
            at[0] + way[0] / length,
            heads_for[1],
            at[2] + way[1] / length,
        ];
        cells.extend([heads_for, ahead].map(cell));
        cells.extend([heads_for, ahead].map(|to| cell([to[0], at[1], to[2]])));
    }
    cells.retain(|&cell| {
        let [x, _, z] = middle(cell);
        distance_sq([x, 0.0, z], [at[0], 0.0, at[2]]) <= DOOR_REACH_SQ
    });
    cells.push(cell(at));
    cells
}

fn to_door(pos: [i32; 3], at: [f64; 3]) -> [f64; 2] {
    let [x, _, z] = middle(pos);
    [x - at[0], z - at[2]]
}

impl OpenDoor {
    fn in_the_way(
        host: &mut dyn ServerHost,
        level: LevelRef,
        mob: MobRef,
        at: [f64; 3],
    ) -> Option<Self> {
        let entity = mob.entity();
        if entity.horizontal_collision(host) != Some(true) || mob.is_done(host) != Some(false) {
            return None;
        }
        let heads_for = mob.wanted_position(host).unwrap_or(at);
        let pos = door_cells(at, heads_for)
            .into_iter()
            .find(|&pos| door_at(host, level, pos).is_some())?;
        let yaw = entity.rotation(host).map_or(0.0, |rotation| rotation[0]);
        swing(host, level, pos, Some(yaw));
        Some(Self {
            pos,
            from: to_door(pos, at),
            left: DOOR_TICKS,
        })
    }

    /// Whether it is time to close: the golem has passed its middle, or 20 ticks are over.
    fn is_over(&self, at: [f64; 3]) -> bool {
        let now = to_door(self.pos, at);
        self.left == 0 || self.from[0] * now[0] + self.from[1] * now[1] < 0.0
    }

    fn tick(mut self, host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<Self> {
        self.left = self.left.saturating_sub(1);
        if !self.is_over(at) {
            return Some(self);
        }
        swing(host, level, self.pos, None);
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DoorKind {
    Door,
    Gate,
}

/// The door or gate a golem can use there.
fn door_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<(DoorKind, BlockState)> {
    let state = level.block_state(host, pos)?;
    let is = |tag| host.block_in_tag(state.block(), tag) == Some(true);
    if is(DOORS) {
        Some((DoorKind::Door, state))
    } else {
        is(GATES).then_some((DoorKind::Gate, state))
    }
}

/// The side a yaw looks to, in the words of the block states.
fn facing(yaw: f32) -> &'static str {
    let quarter = (yaw / 90.0 + 0.5).floor() as i32;
    ["south", "west", "north", "east"][(quarter & 3) as usize]
}

fn opposite(facing: &str) -> &'static str {
    match facing {
        "south" => "north",
        "north" => "south",
        "west" => "east",
        _ => "west",
    }
}

fn door_sound(block: &str, kind: DoorKind, opens: bool) -> String {
    let name = block.rsplit(':').next().unwrap_or(block);
    let wood = if name.contains("cherry") {
        "cherry_wood_"
    } else if name.contains("bamboo") {
        "bamboo_wood_"
    } else if name.contains("crimson") || name.contains("warped") {
        "nether_wood_"
    } else if name.contains("copper") {
        "copper_"
    } else if kind == DoorKind::Door {
        "wooden_"
    } else {
        ""
    };
    let kind = match kind {
        DoorKind::Door => "door",
        DoorKind::Gate => "fence_gate",
    };
    let action = if opens { "open" } else { "close" };
    format!("minecraft:block.{wood}{kind}.{action}")
}

/// Opens the door for a golem with this yaw, or closes it (None). Nothing if it already is, or is gone.
fn swing(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], opens_for: Option<f32>) {
    let Some((kind, state)) = door_at(host, level, pos) else {
        return;
    };
    let opens = opens_for.is_some();
    let open = if opens { "true" } else { "false" };
    let (id, changes) = {
        let states = host.block_states();
        let read = |name| state.property(&states, name).ok().flatten();
        if read("open").is_none_or(|now| now == open) {
            return;
        }
        let mut changes = Vec::new();
        let mut new = state.with(&states, "open", open);
        if kind == DoorKind::Gate
            && let (Some(yaw), Some(now)) = (opens_for, read("facing"))
            && now == opposite(facing(yaw))
        {
            // A gate swings away from who opens it.
            new = new.and_then(|new| new.with(&states, "facing", facing(yaw)));
        }
        changes.extend(new.ok().map(|new| (pos, new)));
        if kind == DoorKind::Door {
            let up = if read("half") == Some("upper") { -1 } else { 1 };
            let other = [pos[0], pos[1] + up, pos[2]];
            let half = level.block_state(host, other);
            let half = half.filter(|half| half.block() == state.block());
            let half = half.and_then(|half| half.with(&states, "open", open).ok());
            changes.extend(half.map(|half| (other, half)));
        }
        (state.block().id(host), changes)
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for (pos, new) in changes {
        if let Err(error) = level.set_block(host, pos, new, flags) {
            log::warn!("a golem could not move the door at {pos:?}: {error:?}");
            return;
        }
    }
    let pitch = level.with_random(host, |r| r.next_float() * 0.1 + 0.9);
    level.play_sound(
        host,
        &door_sound(&id, kind, opens),
        middle(pos),
        SoundSource::Blocks,
        1.0,
        pitch.unwrap_or(1.0),
    );
}

// Footsteps.

/// How far a golem has walked, for its footsteps.
#[derive(Clone, Debug, Default, PartialEq)]
struct Steps {
    last: Option<[f64; 3]>,
    walked: f64,
    next: f64,
}

impl Steps {
    /// A tick's move longer than this was no walk.
    const LEAP: f64 = 2.0;

    /// Whether a foot comes down after the move to `at`.
    fn falls(&mut self, at: [f64; 3], on_ground: bool) -> bool {
        let last = self.last.replace(at).unwrap_or(at);
        let moved = (at[0] - last[0]).hypot(at[2] - last[2]);
        if moved > Self::LEAP {
            return false;
        }
        self.walked += moved * 0.6;
        if !on_ground || self.walked <= self.next {
            return false;
        }
        self.next = self.walked.floor() + 1.0;
        true
    }
}

fn step_sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    at: [f64; 3],
    steps: &mut Steps,
) {
    let on_ground = entity.on_ground(host) == Some(true);
    if !steps.falls(at, on_ground) || entity.is_in_water(host) == Some(true) {
        return;
    }
    let sound = {
        let host: &dyn Host = host;
        let own = level.block_state(host, cell(at));
        // Snow on the ground is what it treads on.
        let snow = own.filter(|own| own.block().id(host) == "minecraft:snow");
        let floor = || level.block_state(host, cell([at[0], at[1] - 0.2, at[2]]));
        let Some(floor) = snow.or_else(floor) else {
            return;
        };
        if floor.block().id(host).ends_with(":air") {
            return;
        }
        host.block_states().sound(floor)
    };
    if let Some(sound) = sound {
        entity.play_sound(host, &sound.step, sound.volume * 0.15, sound.pitch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_comes_before_the_walk_home_and_stone_golems_fear_no_creeper() {
        for kind in GolemKind::ALL {
            let order = order(kind);
            assert!(order.home > 4 && order.watch > order.home && order.idle >= order.watch);
            let stone = matches!(kind, GolemKind::Stone | GolemKind::AdvancedStone);
            assert_eq!(order.flee.is_none(), stone, "{kind:?}");
        }
    }

    #[test]
    fn the_goals_have_names_the_body_keeps() {
        let names = [
            ReturnHome::default().name(),
            FleeCreeper::default().name(),
            Swim.name(),
            WatchPlayer::new(6.0).name(),
            LookAround::default().name(),
        ];
        assert!(names.iter().all(|name| name.starts_with("golem_")));
    }

    #[test]
    fn home_is_the_block_and_those_beside_it() {
        let home = [10, 64, -5];
        assert!(is_home([10.5, 64.0, -4.5], home));
        assert!(is_home([11.5, 64.0, -4.5], home));
        assert!(!is_home([11.7, 64.0, -4.5], home));
        assert!(!is_home([18.5, 64.0, -4.5], home));
    }

    #[test]
    fn a_walk_is_given_up_only_without_new_blocks() {
        let mut progress = Progress::default();
        for x in 0..500 {
            assert!(progress.goes_on([x / 10, 64, 0]));
        }
        // To and fro between two known blocks is no progress.
        let ticks = (0..500).take_while(|n| progress.goes_on([n % 2, 64, 0]));
        let waited = u32::try_from(ticks.count()).unwrap();
        assert!(waited < Progress::PATIENCE && waited + 12 > Progress::PATIENCE);
    }

    #[test]
    fn it_flees_away_from_the_creeper_with_a_jump() {
        let (golem, creeper) = ([0.0, 64.0, 0.0], [3.0, 64.0, 0.0]);
        assert!(leads_away(golem, creeper, [-8.0, 64.0, 2.0]));
        assert!(!leads_away(golem, creeper, [8.0, 64.0, 0.0]));
        let [x, y, z] = leap(golem, [-8.0, 64.0, 0.0], [0.0; 3]);
        assert!((x + 0.8).abs() < 1e-9 && (y - 0.3).abs() < 1e-9 && z.abs() < 1e-9);
    }

    #[test]
    fn a_door_in_the_way_is_found_and_one_further_on_is_not() {
        let at = [0.5, 64.0, 0.5];
        let cells = door_cells(at, [0.5, 64.0, 1.5]);
        assert!(cells.contains(&[0, 64, 1]) && cells.contains(&[0, 64, 0]));
        assert!(!door_cells(at, [0.5, 64.0, 4.5]).contains(&[0, 64, 4]));
        assert_eq!(door_cells(at, at), [[0, 64, 0]]);
    }

    #[test]
    fn a_door_closes_behind_it_or_after_20_ticks() {
        let mut door = OpenDoor {
            pos: [0, 64, 1],
            from: to_door([0, 64, 1], [0.5, 64.0, 0.5]),
            left: DOOR_TICKS,
        };
        assert!(!door.is_over([0.5, 64.0, 1.2]));
        assert!(door.is_over([0.5, 64.0, 1.6]));
        door.left = 0;
        assert!(door.is_over([0.5, 64.0, 0.5]));
    }

    #[test]
    fn a_yaw_faces_a_side() {
        let sides = [0.0, 90.0, 180.0, -90.0, 359.0].map(facing);
        assert_eq!(sides, ["south", "west", "north", "east", "south"]);
        assert_eq!(opposite("east"), "west");
        assert_eq!(opposite("west"), "east");
    }

    #[test]
    fn doors_sound_like_their_wood() {
        let sound = |block, kind| door_sound(block, kind, true);
        assert_eq!(
            sound("minecraft:oak_door", DoorKind::Door),
            "minecraft:block.wooden_door.open"
        );
        assert_eq!(
            sound("minecraft:oak_fence_gate", DoorKind::Gate),
            "minecraft:block.fence_gate.open"
        );
        assert_eq!(
            door_sound("minecraft:warped_door", DoorKind::Door, false),
            "minecraft:block.nether_wood_door.close"
        );
    }

    #[test]
    fn a_foot_falls_every_five_thirds_of_a_block_and_not_in_the_air_or_by_teleport() {
        let mut steps = Steps::default();
        let walk = (0..=100).filter(|n| steps.falls([f64::from(*n) * 0.1, 64.0, 0.0], true));
        // 10 blocks are 6 of its steps, the first at once.
        assert_eq!(walk.count(), 6);
        assert!(!steps.falls([60.0, 64.0, 0.0], true));
        assert!(!steps.falls([61.9, 65.0, 0.0], false));
    }
}
