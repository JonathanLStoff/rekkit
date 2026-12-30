//! Butterflies: their items, the `forestry:butterfly` mob and how it is drawn (`forestry.lepidopterology`).

use super::trees;
use fo::butterflies::{self as fly, Butterfly, State};
use fo::genetics::unit;
use fo::trees::Tree;
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Game, Stack, component_text, machine};
use std::collections::HashSet;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const KIND: &str = "forestry:butterfly";
const BUTTERFLY: &str = "forestry:butterfly_ge";
const SERUM: &str = "forestry:serum_ge";
const CATERPILLAR: &str = "forestry:caterpillar_ge";
const SCOOP: &str = "forestry:scoop";
const CUSTOM_DATA: &str = "minecraft:custom_data";

/// What the goals are doing.
const IDLE: i32 = 0;
const FLEE: i32 = 1;
const MOVE: i32 = 2;
const REST: i32 = 3;

/// The living ones, for the limits.
static SEEN: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

/// Everything one butterfly keeps, saved with it.
static BRAIN: AttachmentType<Compound> = AttachmentType {
    namespace: "forestry",
    name: "butterfly",
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |brain| Ok(brain.clone()),
        decode: |saved| Ok(saved.clone()),
    }),
    copy_on_death: false,
    sync: false,
};

struct Brain {
    bug: Butterfly,
    pollen: Option<Tree>,
    state: State,
    goal: i32,
    target: Option<[i32; 3]>,
    exhaustion: i32,
    egg: i32,
    pollination: i32,
    age: i32,
}

impl Brain {
    fn new(bug: Butterfly) -> Self {
        Self {
            bug,
            pollen: None,
            state: State::Flying,
            goal: IDLE,
            target: None,
            exhaustion: 0,
            egg: 0,
            pollination: 0,
            age: 0,
        }
    }

    fn read(data: &Compound) -> Self {
        let int = |key: &str| match data.get(&key.into()) {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        let bug = machine::get(data, "bug").unwrap_or_else(|| Butterfly::of("mothBrimstone"));
        let mut brain = Self::new(bug);
        brain.pollen = machine::get(data, "pollen");
        brain.state = machine::get(data, "state").unwrap_or(State::Flying);
        // The target and its goal are not saved by the original either; here they live in the same data.
        brain.goal = int("goal");
        brain.target = machine::get(data, "target");
        brain.exhaustion = int("exhaustion");
        brain.egg = int("egg");
        brain.pollination = int("pollination");
        brain.age = int("age");
        brain
    }

    fn write(&self) -> Compound {
        let mut data = Compound::new();
        machine::put(&mut data, "bug", &self.bug);
        if let Some(pollen) = &self.pollen {
            machine::put(&mut data, "pollen", pollen);
        }
        machine::put(&mut data, "state", &self.state);
        if let Some(target) = &self.target {
            machine::put(&mut data, "target", target);
        }
        for (key, value) in [
            ("goal", self.goal),
            ("exhaustion", self.exhaustion),
            ("egg", self.egg),
            ("pollination", self.pollination),
            ("age", self.age),
        ] {
            data.insert(key.into(), Tag::Int(value));
        }
        data
    }
}

fn seen() -> MutexGuard<'static, Option<HashSet<u32>>> {
    SEEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many there are, the gone forgotten.
fn count(host: &dyn ServerHost) -> usize {
    let mut seen = seen();
    let seen = seen.get_or_insert_default();
    seen.retain(|&id| host.entity(id).is_some());
    seen.len()
}

/// `Hooks::server_stopped`.
pub fn forget() {
    *seen() = None;
}

// --- butterflies in items ---------------------------------------------------------------------------------

/// An item (`forestry:butterfly_ge`, `forestry:serum_ge`, `forestry:caterpillar_ge`) that holds `it`.
pub fn butterfly_item(item: &str, it: &Butterfly) -> Stack {
    let species = it.species();
    let title = match item {
        SERUM => format!("{} Serum", species.name),
        CATERPILLAR => format!("{} Caterpillar", species.name),
        _ => species.name.to_string(),
    };
    let mut data = Compound::default();
    machine::put(&mut data, "butterfly", it);
    let mut model = Compound::default();
    model.insert(
        "colors".into(),
        Tag::List(vec![Tag::Int(species.colour as i32)]),
    );
    let mut all = Compound::default();
    all.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    all.insert("minecraft:custom_model_data".into(), Tag::Compound(model));
    all.insert(
        "minecraft:item_name".into(),
        Tag::String(title.as_str().into()),
    );
    Stack {
        item: item.into(),
        count: 1,
        damage: 0,
        extra: component_text::write(&all),
    }
}

pub fn butterfly_in(stack: &Stack) -> Option<Butterfly> {
    match component_text::read(stack.extra.as_deref()?)?.get(&CUSTOM_DATA.into())? {
        Tag::Compound(data) => machine::get(data, "butterfly"),
        _ => None,
    }
}

fn held_or_plain(stack: &Stack) -> Butterfly {
    butterfly_in(stack).unwrap_or_else(|| Butterfly::of("mothBrimstone"))
}

// --- where one flies --------------------------------------------------------------------------------------

/// canTakeFlight at `pos`.
pub fn can_fly(game: &Game, pos: [i32; 3], it: &Butterfly) -> bool {
    let day = (0..13_000).contains(&game.native_day_time().rem_euclid(24_000));
    let raining = game.level.is_raining(&*game.host) == Some(true);
    let (temperature, humidity) = trees::climate_at(game, pos);
    it.can_take_flight(day, raining, temperature, humidity)
}

fn add([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [x + dx, y + dy, z + dz]
}

fn is_air(game: &Game, pos: [i32; 3]) -> bool {
    matches!(
        game.native_block(pos).as_str(),
        "minecraft:air" | "minecraft:cave_air"
    )
}

fn replaceable(game: &Game, pos: [i32; 3]) -> bool {
    let state = game.level.block_state(&*game.host, pos);
    state.and_then(|state| game.host.block_states().replaceable(state)) == Some(true)
}

fn liquid(game: &Game, pos: [i32; 3]) -> bool {
    matches!(
        game.native_block(pos).as_str(),
        "minecraft:water" | "minecraft:lava"
    )
}

fn spawn_at(game: &mut Game, pos: [i32; 3], it: &Butterfly) -> bool {
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.1,
        f64::from(pos[2]) + 0.5,
    ];
    let Some(entity) = game
        .level
        .spawn_mob(game.host, KIND, at, SpawnReason::Event)
    else {
        return false;
    };
    let data = Brain::new(it.clone()).write();
    if let Err(error) = ButterflyPart::edit_state(game.host, entity, |_, kept| *kept = data) {
        log::warn!("{KIND} at {pos:?} keeps no genes: {error}");
    }
    seen().get_or_insert_default().insert(entity.id());
    true
}

/// Spawns on the first air side of the leaf (west, east, north, south); false if none.
pub fn hatch(game: &mut Game, pos: [i32; 3], it: &Butterfly) -> bool {
    let sides = [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]];
    let free = sides
        .iter()
        .map(|&side| add(pos, side))
        .find(|&at| is_air(game, at));
    free.is_some_and(|at| spawn_at(game, at, it))
}

/// ButterflySpawner on a leaf's tick: rolls, limits, climate, first free side.
pub fn from_leaf(game: &mut Game, pos: [i32; 3], rng: &mut XorShift64, sappiness: f32, given: f32) {
    let Some(bug) = fly::spawn(rng, sappiness, given) else {
        return;
    };
    // No species names a biome, so `can_spawn` adds nothing to the flight check.
    if count(game.host) <= fly::SPAWN_LIMIT && can_fly(game, pos, &bug) {
        hatch(game, pos, &bug);
    }
}

// --- the goals --------------------------------------------------------------------------------------------

fn below(rng: &mut XorShift64, n: i32) -> i32 {
    (unit(rng) * n as f32) as i32
}

fn valid(game: &Game, to: [i32; 3], bug: &Butterfly, upward: bool) -> bool {
    let (temperature, humidity) = trees::climate_at(game, to);
    (upward || !liquid(game, to)) && replaceable(game, to) && bug.stands(temperature, humidity)
}

/// getRandomDestination, or the upward one.
fn destination(
    game: &Game,
    at: [i32; 3],
    bug: &Butterfly,
    rng: &mut XorShift64,
    upward: bool,
) -> Option<[i32; 3]> {
    let to = if upward || liquid(game, at) {
        add(at, [0, below(rng, 10) + 2, 0])
    } else {
        add(
            at,
            [below(rng, 33) - 16, below(rng, 15) - 7, below(rng, 33) - 16],
        )
    };
    valid(game, to, bug, upward || liquid(game, at)).then_some(to)
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

fn flee(game: &mut Game, at: [f64; 3], brain: &mut Brain, rng: &mut XorShift64) {
    let reach = f64::from(brain.bug.species().flight_distance);
    let players = game.level.online_players(&*game.host).unwrap_or_default();
    for player in players {
        let Some(them) = player.entity().position(&*game.host) else {
            continue;
        };
        let seen = || {
            game.level.line_of_sight(
                &*game.host,
                [at[0], at[1] + 0.2, at[2]],
                [them[0], them[1] + 1.6, them[2]],
            )
        };
        if distance_squared(at, them) > reach * reach
            || player.entity().pose(&*game.host) == Some("crouching")
            || seen() != Some(true)
        {
            continue;
        }
        let here = at.map(|c| c.floor() as i32);
        let Some(to) = destination(game, here, &brain.bug, rng, false) else {
            return;
        };
        let end = to.map(f64::from);
        if distance_squared(them, end) < distance_squared(them, at) {
            return;
        }
        (brain.goal, brain.target, brain.state) = (FLEE, Some(to), State::Flying);
        return;
    }
}

/// AIButterflyRest.canLand.
fn can_land(game: &Game, pos: [i32; 3], bug: &Butterfly) -> bool {
    let under = add(pos, [0, -1, 0]);
    let id = game.native_block(under);
    if !replaceable(game, pos) || is_air(game, under) || liquid(game, under) {
        return false;
    }
    let (temperature, humidity) = trees::climate_at(game, under);
    let here = game.native_block(pos);
    let plant = !matches!(here.as_str(), "minecraft:air" | "minecraft:cave_air");
    let perch = ["_fence", "_wall", "leaves"]
        .iter()
        .any(|end| id.ends_with(end));
    (plant || perch) && bug.stands(temperature, humidity)
}

/// Mating and pollination, on the block it rests on. True if the butterfly dies of it.
fn interact(game: &mut Game, pos: [i32; 3], brain: &mut Brain, rng: &mut XorShift64) -> bool {
    let rest = add(pos, [0, -1, 0]);
    if is_air(game, rest) {
        return false;
    }
    if brain.egg <= 0
        && brain.bug.mate.is_some()
        && count(game.host) <= fly::SPAWN_LIMIT
        && let Some(child) = brain.bug.caterpillar(rng)
        && trees::nurse(game, rest, &child)
    {
        brain.egg = fly::COOLDOWN;
        return below(rng, brain.bug.fertility().max(1)) == 0;
    }
    // shortcut: every pollen source is one of our leaves or a vanilla one; the flower gene is not asked
    if brain.pollination <= 0 {
        let done = match brain.pollen.take() {
            None => {
                brain.pollen = trees::pollen_at(game, rest);
                brain.pollen.is_some()
            }
            Some(pollen) => {
                let done = trees::pollinate(game, rest, &pollen);
                if !done {
                    brain.pollen = Some(pollen);
                }
                done
            }
        };
        if done {
            brain.pollination = fly::COOLDOWN;
        }
    }
    false
}

/// One tick of the goals; true if it dies of mating.
fn think(game: &mut Game, at: [f64; 3], brain: &mut Brain, rng: &mut XorShift64) -> bool {
    let pos = at.map(|c| c.floor() as i32);
    if brain.goal != FLEE {
        flee(game, at, brain, rng);
    }
    let flies = can_fly(game, pos, &brain.bug);
    if brain.goal != FLEE {
        if brain.state == State::Resting && interact(game, pos, brain, rng) {
            return true;
        }
        if brain.goal != REST
            && (brain.exhaustion >= fly::EXHAUSTION_REST || !flies)
            && can_land(game, pos, &brain.bug)
        {
            (brain.goal, brain.target, brain.state) = (REST, None, State::Resting);
        }
    }
    if brain.goal == REST {
        brain.exhaustion = (brain.exhaustion - 1).max(0);
        if (brain.exhaustion <= 0 && flies) || liquid(game, pos) {
            brain.goal = IDLE;
        }
        return false;
    }
    let near = |to: [i32; 3]| distance_squared(at, to.map(f64::from)) <= 4.0;
    if brain.goal != IDLE && brain.state.moves() && brain.target.is_some_and(|to| !near(to)) {
        // shortcut: no collision is told to a mod, so only the 1 in 300 change of mind
        if liquid(game, pos) {
            brain.target = destination(game, pos, &brain.bug, rng, true);
        } else if below(rng, 300) == 0 {
            brain.target = destination(game, pos, &brain.bug, rng, false);
        }
        brain.exhaustion += 1;
        return false;
    }
    let rise = below(rng, 64) == 0;
    brain.target = destination(game, pos, &brain.bug, rng, rise);
    brain.goal = if brain.target.is_some() { MOVE } else { IDLE };
    brain.state = match brain.target {
        None => State::Hover,
        Some(_) if rise => State::Rising,
        Some(_) => State::Flying,
    };
    false
}

struct ButterflyPart;

impl EntityPartState for ButterflyPart {
    type Data = Compound;
    const DATA: &'static AttachmentType<Compound> = &BRAIN;
}

#[mod_api::horizon_part]
impl EntityPart for ButterflyPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        let (Some(level), Some(at)) = (entity.level(&*host), entity.position(&*host)) else {
            return;
        };
        let (Some(living), Some(mob)) = (host.living(entity), host.mob(entity)) else {
            return;
        };
        if living.alive(&*host) == Some(false) {
            return;
        }
        // Its template's goals come back with every load.
        for goal in mob.goals(&*host).unwrap_or_default() {
            mob.remove_goal(host, goal.id);
        }
        for goal in mob.target_goals(&*host).unwrap_or_default() {
            mob.remove_target_goal(host, goal.id);
        }
        entity.set_no_gravity(host, true);
        entity.set_silent(host, true);
        seen().get_or_insert_default().insert(entity.id());

        let Ok(data) = Self::state(&*host, entity) else {
            return;
        };
        let mut brain = Brain::read(&data);
        brain.age += 1;
        brain.egg = (brain.egg - 1).max(0);
        brain.pollination = (brain.pollination - 1).max(0);

        let game = &mut Game::at(host, level);
        let pos = at.map(|c| c.floor() as i32);
        let mut rng = trees::dice(game, add(pos, [entity.id() as i32, 0, 0]));
        let spent = think(game, at, &mut brain, &mut rng);

        let mut velocity = entity.velocity(&*game.host).unwrap_or_default();
        velocity[1] *= 0.6;
        if brain.state.moves()
            && let Some(to) = brain.target
        {
            for (i, top) in [0.5, 0.7, 0.5].into_iter().enumerate() {
                let off = f64::from(to[i]) + if i == 1 { 0.1 } else { 0.5 } - at[i];
                velocity[i] += (off.signum() * top - velocity[i]) * 0.1;
            }
            let yaw = velocity[2].atan2(velocity[0]) * 180.0 / PI - 90.0;
            entity.set_rotation(game.host, yaw as f32, 0.0);
        }
        entity.set_velocity(game.host, velocity);

        // Its name and the vanilla scale attribute are what a client can read of it.
        let species = brain.bug.species();
        let _ = entity.set_custom_name(game.host, Some(Text::literal(species.name)));
        living.set_attribute_base(game.host, "minecraft:scale", f64::from(brain.bug.size()));

        let data = brain.write();
        if let Err(error) = Self::edit_state(game.host, entity, |_, kept| *kept = data) {
            log::debug!("{KIND} {} has no state this tick: {error}", entity.id());
        }
        // Hurt last: it may kill, and the drops are read from what was just saved.
        let worn_out = brain.exhaustion > fly::EXHAUSTION_CONSUMPTION && below(&mut rng, 20) == 0;
        if worn_out || brain.age > fly::MAX_LIFESPAN {
            entity.hurt(game.host, "minecraft:generic", 1.0, None, None);
        }
        if spent {
            entity.hurt(game.host, "minecraft:generic", 1000.0, None, None);
        }
    }
}

/// `Hooks::living_drops`: its loot and the pollen it carried.
pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
    if event.kind != KIND {
        return Flow::Continue;
    }
    let Some(entity) = host.entity(event.entity) else {
        return Flow::Continue;
    };
    let (Some(level), Some(at), Ok(data)) = (
        entity.level(&*host),
        entity.position(&*host),
        ButterflyPart::state(&*host, entity),
    ) else {
        return Flow::Continue;
    };
    let brain = Brain::read(&data);
    let game = &mut Game::at(host, level);
    let pos = at.map(|c| c.floor() as i32);
    let mut rng = trees::dice(game, pos);
    for item in brain.bug.loot(&mut rng) {
        game.pop_resource(pos, trees::plain(item, 1));
    }
    if let Some(pollen) = &brain.pollen {
        game.pop_resource(pos, trees::tree_item("forestry:pollen_fertile", pollen, 1));
    }
    Flow::Continue
}

/// `Hooks::entity_interact`: a scoop catches it.
pub fn entity_interact(
    host: HostSide,
    event: &mut EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != KIND {
        return None;
    }
    let item = event.stack.map(|stack| stack.item());
    match host {
        HostSide::Server(host) => {
            if item?.id(&*host) != SCOOP {
                return None;
            }
            let entity = host.entity(event.entity as u32)?;
            let (level, at) = (entity.level(&*host)?, entity.position(&*host)?);
            let brain = Brain::read(&ButterflyPart::state(&*host, entity).ok()?);
            // shortcut: no tracker of caught species yet, when the analyzer's is kept
            let game = &mut Game::at(host, level);
            game.pop_resource(
                at.map(|c| c.floor() as i32),
                butterfly_item(BUTTERFLY, &brain.bug),
            );
            entity.discard(game.host);
            Some(InteractionResult::Success)
        }
        HostSide::Client(host) => (item?.id(&*host) == SCOOP).then_some(InteractionResult::Success),
    }
}

// --- the items --------------------------------------------------------------------------------------------

enum Germ {
    Butterfly,
    Caterpillar,
}

#[mod_api::horizon_part]
impl ItemPart for Germ {
    fn on_entity_item_update(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnEntityItemUpdateEvent<'_>,
    ) -> Flow {
        if !matches!(self, Self::Butterfly) {
            return Flow::Continue;
        }
        let entity = event.item.entity();
        let (Some(level), Some(at)) = (entity.level(&*host), entity.position(&*host)) else {
            return Flow::Continue;
        };
        if event.item.age(&*host).is_none_or(|age| age < 80) {
            return Flow::Continue;
        }
        let Some(stack) = event.item.stack(&*host) else {
            return Flow::Continue;
        };
        let game = &mut Game::at(host, level);
        let pos = at.map(|c| c.floor() as i32);
        let mut rng = trees::dice(game, add(pos, [entity.id() as i32, 0, 0]));
        if below(&mut rng, 24) != 0 {
            return Flow::Continue;
        }
        let bug = held_or_plain(&game.stack(&stack));
        if !can_fly(game, pos, &bug)
            || count(game.host) > fly::ENTITY_LIMIT
            || !spawn_at(game, pos, &bug)
        {
            return Flow::Continue;
        }
        if stack.count() > 1 {
            let mut fewer = stack.clone();
            let _ = fewer.set_count(stack.count() - 1);
            let _ = event.item.set_stack(game.host, fewer);
        } else {
            entity.discard(game.host);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let (Self::Caterpillar, HostSide::Server(host)) = (self, host) else {
            return None;
        };
        let game = &mut Game::new(host)?.with_player(event.player, Some(event.stack));
        let bug = held_or_plain(game.held()?);
        let pos = event.pos;
        if !trees::nurse(game, pos, &bug) {
            return None;
        }
        game.play_sound(
            "minecraft:block.grass.break",
            pos.map(|c| f64::from(c) + 0.5),
            1.0,
            0.8,
        );
        if !game.is_creative() {
            game.consume_held();
        }
        Some(InteractionResult::Success)
    }
}

// --- mating by hand ---------------------------------------------------------------------------------------

/// `MatingRecipe`: a butterfly and a serum make the butterfly mated. Whatever else lies in the grid is lost,
/// as in the original.
struct Mating {
    butterfly: ItemKey,
    serum: ItemKey,
}

impl Mating {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let only = |key: ItemKey| {
            let mut all = grid.cells.iter().flatten().filter(|s| s.item() == key);
            let one = all.next()?;
            all.next().is_none().then_some(one)
        };
        let genes = |stack: &ItemStack| {
            let Some(Tag::Compound(data)) = stack
                .components()?
                .as_nbt()
                .get(&CUSTOM_DATA.into())
                .cloned()
            else {
                return None;
            };
            machine::get::<Butterfly>(&data, "butterfly")
        };
        let mut bug = genes(only(self.butterfly)?)?;
        let serum = genes(only(self.serum)?)?;
        if bug.mate.is_some() {
            return None;
        }
        bug.mate = Some(serum.genome);
        rekkit_hooks::game::build(self.butterfly, &butterfly_item(BUTTERFLY, &bug))
    }
}

impl CraftingRecipeKind for Mating {
    type Value = bool;

    fn codec(&self) -> Option<CraftingRecipeCodec<bool>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, _: &str) -> Result<bool, String> {
        Ok(true)
    }

    fn write(&self, _: &bool) -> Result<String, String> {
        Ok("{}".into())
    }

    fn matches(&self, _: &bool, grid: CraftingGrid) -> bool {
        self.craft(&grid).is_some()
    }

    fn assemble(&self, _: &bool, grid: CraftingGrid) -> Option<ItemStack> {
        self.craft(&grid)
    }
}

// --- its look ---------------------------------------------------------------------------------------------

struct Seen;

impl EntityRenderStateModifier for Seen {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let name = entity.name(host).unwrap_or_default();
        values.set("forestry:species", Tag::String(name.as_str().into()));
        Ok(())
    }
}

/// `Hooks::register_entity_render_state_modifiers`.
pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    event.modifiers.register(KIND.into(), Arc::new(Seen));
}

/// `ModelButterfly`: name, box origin and size, texture place, pivot.
type Part = (&'static str, [f32; 3], [f32; 3], [i32; 2], [f32; 3]);
const PARTS: [Part; 5] = [
    (
        "wing_right",
        [-7.0, 0.0, -6.0],
        [7.0, 1.0, 13.0],
        [0, 0],
        [-0.5, 0.5, 0.0],
    ),
    (
        "wing_left",
        [0.0, 0.0, -6.0],
        [7.0, 1.0, 13.0],
        [0, 14],
        [0.5, 0.5, 0.0],
    ),
    ("eye_right", [0.0; 3], [1.0; 3], [40, 9], [-1.1, -0.5, -4.5]),
    ("eye_left", [0.0; 3], [1.0; 3], [40, 7], [0.1, -0.5, -4.5]),
    ("body", [0.0, 0.0, -4.0], [1.0, 1.0, 6.0], [40, 0], [0.0; 3]),
];

fn model() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for (name, origin, size, tex, at) in PARTS {
        let cube = CubeListBuilder::create()
            .tex_offs(tex[0], tex[1])
            .add_box(origin, size);
        mesh.add_or_replace_child(root, name, cube, PartPose::offset(at[0], at[1], at[2]));
    }
    LayerDefinition::create(mesh, 64, 32).bake_root()
}

/// The wing yaw of `RenderButterflyItem`, `ms` into its flapping: irregular for one that sits or hovers.
fn flap(ms: u64, irregular: bool) -> f32 {
    let mut at = (ms % 1024) as f32 / 1024.0;
    if irregular {
        let nth = ms / 1024;
        if nth.is_multiple_of(11) {
            return 0.75;
        }
        if nth.is_multiple_of(7) {
            at = (at * 4.0) % 1.0;
        } else if nth.is_multiple_of(19) {
            at = (at * 6.0) % 1.0;
        }
    }
    if at < 0.5 { 0.75 + at } else { 1.75 - at }
}

struct Look {
    model: ModelPart,
}

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(Tag::String(name)) = entity.values.get("forestry:species") else {
            return Ok(());
        };
        let Ok(name) = name.to_string() else {
            return Ok(());
        };
        let Some(species) = fly::SPECIES.iter().find(|species| species.name == name) else {
            return Ok(());
        };
        let species = species.uid.to_lowercase();
        // shortcut: its state does not reach the client, so it flaps irregularly when it does not move
        let moves = entity
            .living
            .as_ref()
            .is_some_and(|living| living.walk_animation_speed > 0.01);
        let hash = species
            .bytes()
            .fold(0u64, |sum, b| sum.wrapping_mul(31).wrapping_add(b.into()));
        let ms = (f64::from(entity.age) * 50.0) as u64 + if moves { 0 } else { hash % 100_000 };
        let roll = (flap(ms, !moves) * 1.3).cos() * std::f32::consts::PI * 0.25;
        let mut model = self.model.clone();
        for (name, z) in [
            ("wing_right", roll),
            ("wing_left", -roll),
            ("body", std::f32::consts::FRAC_PI_4),
        ] {
            if let Some(part) = model.get_child_mut(name) {
                part.z_rot = z;
            }
        }
        if let Some(living) = &entity.living {
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        }
        let size = entity.living.as_ref().map_or(1.0, |living| living.scale);
        draw.scale([size; 3]);
        draw.scale([1.0, -1.0, -1.0]);
        draw.translate([0.0, -1.501, 0.0]);
        draw.translate([0.0, 20.0 / 16.0 / size, 0.0]);
        let texture = format!("forestry:textures/entity/butterflies/{species}.png");
        if draw.model_part(&model, &texture, 0xFF_FFFF) {
            Ok(())
        } else {
            Err(format!("no texture {texture}"))
        }
    }
}

/// `Hooks::register_entity_renderers`.
pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event
        .renderers
        .register(KIND.into(), Arc::new(Look { model: model() }));
}

pub fn register(r: &mut dyn Registrar) {
    let attributes = [
        ("minecraft:max_health", 20.0),
        ("minecraft:safe_fall_distance", 1024.0),
        ("minecraft:fall_damage_multiplier", 0.0),
        ("minecraft:attack_damage", 0.0),
    ];
    if let Err(error) = r.declare_entity_attributes(
        "butterfly",
        "minecraft:silverfish",
        attributes.map(|(id, base)| (id.into(), base)).into(),
    ) {
        log::error!("forestry:butterfly: {error:?}");
    }
    if let Err(error) = r.entity_part_with_state(KIND, ButterflyPart) {
        log::error!("{error}");
    }
    let mating = Mating {
        butterfly: r.item_key(BUTTERFLY),
        serum: r.item_key(SERUM),
    };
    r.register_crafting_recipe_serializer("forestry:mating", mating);
    for (id, item) in [
        (BUTTERFLY, Germ::Butterfly),
        (CATERPILLAR, Germ::Caterpillar),
    ] {
        let key = r.item_key(id);
        r.item_part(key, item);
    }
}
