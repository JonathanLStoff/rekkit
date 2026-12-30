//! The energy and liquid conduits on the engine. The rules are in `thermal::conduit`; this file
//! reads and saves each conduit's state (its joint and its share of the grid's store) and runs each
//! grid once a game tick. A conduit's share is its own NBT, so a grid split or joined keeps every
//! unit: the grid's total is the sum of the shares of its conduits.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::*;
use rekkit_core::fluid::FluidStack;
use rekkit_core::grid::BlockPos as GridPos;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::conduit::{FLUID_CONDUIT, FluidConduit, fluid_neighbor};
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver};
use rekkit_hooks::{Entity, Game, game};
use thermal::carried::viscosity_of;
use thermal::conduit::{
    ConduitKind, EnergyGrid, Joint, LiquidGrid, SideState, components, divide_by_conduits,
};

const ENERGY: &str = "thermal_rustpansion:conduit_energy";
const LIQUID: &str = "thermal_rustpansion:conduit_liquid";
/// The saved state of a conduit, as JSON.
const STATE: &str = "conduit";

type Ran = HashSet<(LevelRef, [i32; 3])>;

/// The conduits whose grid already ran this game tick: a grid runs once, from the first of its conduits to tick.
static RAN: Mutex<Option<(i64, Ran)>> = Mutex::new(None);

/// A removed conduit's share, waiting for a neighbour of its kind to take it on its next tick.
struct Spilt {
    /// The game time a conduit first saw it at: the removal tells neither time nor dimension.
    since: Option<i64>,
    kind: ConduitKind,
    pos: [i32; 3],
    rf: u64,
    liquid: Option<FluidStack>,
}

static SPILT: Mutex<Vec<Spilt>> = Mutex::new(Vec::new());

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct State {
    joint: Joint,
    rf: u64,
    liquid: Option<FluidStack>,
}

fn kind_of(id: &str) -> Option<ConduitKind> {
    match id {
        ENERGY => Some(ConduitKind::Energy),
        LIQUID => Some(ConduitKind::Liquid),
        _ => None,
    }
}

fn load(nbt: &Compound, kind: ConduitKind) -> State {
    let saved: Option<State> = match nbt.get(&STATE.into()) {
        Some(Tag::String(text)) => ::serde_json::from_str(&text.to_string_lossy()).ok(),
        _ => None,
    };
    saved.unwrap_or_else(|| State {
        joint: Joint::new(kind),
        rf: 0,
        liquid: None,
    })
}

fn save(nbt: &mut Compound, state: &State) {
    if let Ok(text) = ::serde_json::to_string(state) {
        nbt.insert(STATE.into(), Tag::String(text.as_str().into()));
    }
}

fn beside(pos: [i32; 3], dir: Side) -> [i32; 3] {
    let [x, y, z] = dir.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn adjacent(a: [i32; 3], b: [i32; 3]) -> bool {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs() == 1
}

fn name(dir: Side) -> &'static str {
    match dir {
        Side::Down => "down",
        Side::Up => "up",
        Side::North => "north",
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
    }
}

/// Where a conduit's state is read and written: its own NBT (the block entity that is ticking, read
/// from its copy and never looked up), or any other block entity through the engine.
struct Site<'a> {
    me: [i32; 3],
    nbt: Option<&'a mut Compound>,
}

impl Site<'_> {
    fn read(&self, game: &mut Game<'_>, pos: [i32; 3]) -> Option<State> {
        let kind = kind_of(&game.native_block(pos))?;
        if pos == self.me
            && let Some(nbt) = &self.nbt
        {
            return Some(load(nbt, kind));
        }
        game.native_with_mod_block_entity(pos, |other| load(&other.nbt, kind))
    }

    fn write(&mut self, game: &mut Game<'_>, pos: [i32; 3], state: &State) {
        if pos == self.me
            && let Some(nbt) = self.nbt.as_deref_mut()
        {
            save(nbt, state);
            return;
        }
        game.native_with_mod_block_entity(pos, |other| save(&mut other.nbt, state));
    }
}

/// The conduits of this one's grid, with their states. Every conduit is read, so the rules can
/// work out which of them are joined.
fn cluster(game: &mut Game<'_>, site: &Site<'_>) -> Vec<([i32; 3], State)> {
    let mut seen = HashSet::new();
    let mut queue = vec![site.me];
    let mut found: HashMap<[i32; 3], State> = HashMap::new();
    while let Some(pos) = queue.pop() {
        if !seen.insert(pos) {
            continue;
        }
        let Some(state) = site.read(game, pos) else {
            continue;
        };
        for dir in Side::ALL {
            queue.push(beside(pos, dir));
        }
        found.insert(pos, state);
    }
    let joints: HashMap<GridPos, Joint> = found
        .iter()
        .map(|(p, s)| (GridPos(p[0], p[1], p[2]), s.joint))
        .collect();
    let mine = GridPos(site.me[0], site.me[1], site.me[2]);
    let Some(group) = components(&joints).into_iter().find(|g| g.contains(&mine)) else {
        return Vec::new();
    };
    group
        .into_iter()
        .filter_map(|GridPos(x, y, z)| found.get(&[x, y, z]).map(|s| ([x, y, z], s.clone())))
        .collect()
}

/// Whether something that takes or gives this kind's resource is on `dir` of `pos`.
fn machine(game: &mut Game<'_>, pos: [i32; 3], dir: Side, kind: ConduitKind) -> bool {
    match kind {
        ConduitKind::Energy => receiver(game, pos, dir).is_some(),
        ConduitKind::Liquid => {
            let at = beside(pos, dir);
            let face = game::face(dir.opposite());
            // The handler, not a trial drain: an empty tank gives nothing and still connects.
            fluid_neighbor(game, pos, dir).is_some()
                || game
                    .level
                    .capability(game.host, &FLUIDS, at, Some(face))
                    .is_some()
        }
    }
}

/// Works out the sides from the blocks around: a same-kind conduit joins unless it holds another
/// liquid, a machine is a machine, and a side the wrench linked to air stays linked.
fn look(
    game: &mut Game<'_>,
    pos: [i32; 3],
    kind: ConduitKind,
    liquid: Option<&FluidStack>,
    joint: &mut Joint,
) {
    joint.kind = kind;
    for dir in Side::ALL {
        let next = match kind_of(&game.native_block(beside(pos, dir))) {
            Some(other) if other == kind => {
                let theirs = game
                    .native_with_mod_block_entity(beside(pos, dir), |e| load(&e.nbt, kind).liquid)
                    .flatten();
                match (liquid, theirs) {
                    (Some(a), Some(b)) if a.fluid_id != b.fluid_id => SideState::Closed,
                    _ => SideState::Linked,
                }
            }
            Some(_) => SideState::Closed,
            None if machine(game, pos, dir, kind) => SideState::Machine,
            None if joint.side(dir) == SideState::Linked => SideState::Linked,
            None => SideState::Closed,
        };
        joint.set_side(dir, next);
    }
}

/// Writes the grid's energy back: each conduit gets an even share, the first the remainder.
fn store_rf(game: &mut Game<'_>, site: &mut Site<'_>, members: &[([i32; 3], State)], total: u64) {
    let ones = vec![1u32; members.len()];
    for ((pos, state), rf) in members.iter().zip(divide_by_conduits(total, &ones)) {
        let mut next = state.clone();
        next.rf = rf;
        site.write(game, *pos, &next);
    }
}

/// The grid's liquid, or None when its conduits hold two different fluids (then nothing moves).
fn liquid_grid(members: &[([i32; 3], State)]) -> Option<LiquidGrid> {
    let mut ids: Vec<&str> = members
        .iter()
        .filter_map(|(_, s)| s.liquid.as_ref().map(|f| f.fluid_id.as_str()))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() > 1 {
        return None;
    }
    let mut grid = LiquidGrid::new(members.len() as u32);
    let total: u64 = members
        .iter()
        .map(|(_, s)| s.liquid.as_ref().map_or(0, |f| u64::from(f.amount_mb)))
        .sum();
    if let (Some(id), 1..) = (ids.first(), total) {
        let held = FluidStack::new((*id).to_owned(), u32::try_from(total).unwrap_or(u32::MAX));
        grid.fill(held.clone(), viscosity_of(id), false);
        // `fill` stops at capacity; a grid that shrank keeps all it held.
        grid.tank.contents = Some(held);
    }
    Some(grid)
}

/// Writes the grid's liquid back, split the same way as the energy.
fn store_liquid(
    game: &mut Game<'_>,
    site: &mut Site<'_>,
    members: &[([i32; 3], State)],
    grid: &LiquidGrid,
) {
    let fluid = grid.tank.fluid_id().map(str::to_owned);
    let ones = vec![1u32; members.len()];
    let amounts = divide_by_conduits(u64::from(grid.tank.amount_mb()), &ones);
    for ((pos, state), amount) in members.iter().zip(amounts) {
        let mut next = state.clone();
        next.liquid = match (&fluid, amount) {
            (Some(id), 1..) => Some(FluidStack::new(
                id.clone(),
                u32::try_from(amount).unwrap_or(u32::MAX),
            )),
            _ => None,
        };
        site.write(game, *pos, &next);
    }
}

/// One energy step of a grid: its output nodes push, its input nodes pull, the rest is kept.
fn energy_step(game: &mut Game<'_>, site: &mut Site<'_>, members: &[([i32; 3], State)]) {
    let nodes = members.iter().filter(|(_, s)| s.joint.is_node()).count() as u32;
    let mut grid = EnergyGrid::new(members.len() as u32, nodes);
    grid.buffer.stored_rf = members.iter().map(|(_, s)| s.rf).sum();

    let mut caps = Vec::new();
    let mut wants = Vec::new();
    for (pos, state) in members {
        if state.joint.mode != thermal::conduit::NodeMode::Output {
            continue;
        }
        for dir in Side::ALL {
            if state.joint.side(dir) != SideState::Machine {
                continue;
            }
            if let Some(cap) = receiver(game, *pos, dir) {
                wants.push(cap.receive_rf(game.host, grid.buffer.stored_rf, true));
                caps.push(cap);
            }
        }
    }
    for (cap, share) in caps.iter().zip(grid.share(&wants)) {
        let got = cap.receive_rf(game.host, share, false);
        grid.receive(share - got, false);
    }

    for (pos, state) in members {
        if state.joint.mode != thermal::conduit::NodeMode::Input {
            continue;
        }
        for dir in Side::ALL {
            if state.joint.side(dir) != SideState::Machine {
                continue;
            }
            let Some(cap) = receiver(game, *pos, dir) else {
                continue;
            };
            let room = grid
                .buffer
                .capacity_rf
                .saturating_sub(grid.buffer.stored_rf);
            if room > 0 {
                let got = cap.extract_rf(game.host, room, false);
                grid.receive(got, false);
            }
        }
    }
    store_rf(game, site, members, grid.buffer.stored_rf);
}

/// One liquid step of a grid: its input nodes pull from tanks, its output nodes push into them.
fn liquid_step(game: &mut Game<'_>, site: &mut Site<'_>, members: &[([i32; 3], State)]) {
    let Some(mut grid) = liquid_grid(members) else {
        return;
    };
    for (pos, state) in members {
        if state.joint.mode != thermal::conduit::NodeMode::Input {
            continue;
        }
        for dir in Side::ALL {
            let limit = grid.pull_limit();
            if state.joint.side(dir) != SideState::Machine || limit == 0 {
                continue;
            }
            let (at, face) = (beside(*pos, dir), game::face(dir.opposite()));
            let Some((id, mb)) = game.drain_fluid(at, face, limit, false) else {
                continue;
            };
            let viscosity = viscosity_of(&id);
            let accepted = grid.fill(FluidStack::new(id.clone(), mb), viscosity, true);
            if accepted > 0 && game.drain_fluid(at, face, accepted, true).is_some() {
                grid.fill(FluidStack::new(id, accepted), viscosity, false);
            }
        }
    }
    if let Some(id) = grid.tank.fluid_id().map(str::to_owned) {
        let mut targets = Vec::new();
        let mut wants = Vec::new();
        for (pos, state) in members {
            if state.joint.mode != thermal::conduit::NodeMode::Output {
                continue;
            }
            for dir in Side::ALL {
                if state.joint.side(dir) != SideState::Machine {
                    continue;
                }
                let (at, face) = (beside(*pos, dir), game::face(dir.opposite()));
                wants.push(game.fill_fluid(at, face, &id, grid.effective_throughput(), false));
                targets.push((at, face));
            }
        }
        for ((at, face), out) in targets.into_iter().zip(grid.share(&wants)) {
            if out == 0 {
                continue;
            }
            let took = game.fill_fluid(at, face, &id, out, true);
            if took < out {
                grid.fill(
                    FluidStack::new(id.clone(), out - took),
                    viscosity_of(&id),
                    false,
                );
            }
        }
    }
    store_liquid(game, site, members, &grid);
}

/// Runs the grid of this conduit, unless a conduit of it already ran this game tick.
fn grid_tick(game: &mut Game<'_>, site: &mut Site<'_>, kind: ConduitKind) {
    let now = game.game_time();
    {
        let Ok(mut ran) = RAN.lock() else {
            return;
        };
        let (time, done) = ran.get_or_insert_with(|| (now, HashSet::new()));
        if *time != now {
            *time = now;
            done.clear();
        }
        if done.contains(&(game.level, site.me)) {
            return;
        }
    }
    let members = cluster(game, site);
    if let Ok(mut ran) = RAN.lock()
        && let Some((_, done)) = ran.as_mut()
    {
        done.extend(members.iter().map(|(p, _)| (game.level, *p)));
    }
    match kind {
        ConduitKind::Energy => energy_step(game, site, &members),
        ConduitKind::Liquid => liquid_step(game, site, &members),
    }
}

/// Takes on the shares of removed neighbours of the same kind.
fn take_spilt(now: i64, kind: ConduitKind, me: [i32; 3], state: &mut State) {
    let Ok(mut spilt) = SPILT.lock() else {
        return;
    };
    // What no neighbour took by the next tick is lost with its conduit, not kept for one placed later.
    spilt.retain_mut(|s| {
        if (now - *s.since.get_or_insert(now)).abs() > 1 {
            return false;
        }
        if s.kind != kind || !adjacent(s.pos, me) {
            return true;
        }
        match (&state.liquid, &s.liquid) {
            (Some(held), Some(new)) if held.fluid_id != new.fluid_id => return true,
            (None, Some(new)) => state.liquid = Some(new.clone()),
            (Some(held), Some(new)) => {
                let amount = held.amount_mb.saturating_add(new.amount_mb);
                state.liquid = Some(FluidStack::new(held.fluid_id.clone(), amount));
            }
            _ => {}
        }
        state.rf = state.rf.saturating_add(s.rf);
        false
    });
}

/// The energy a neighbour's RF port sees: the grid's store and its limits.
fn rf_store(game: &mut Game<'_>, site: &Site<'_>) -> RfStore {
    let members = cluster(game, site);
    let nodes = members.iter().filter(|(_, s)| s.joint.is_node()).count() as u32;
    let grid = EnergyGrid::new(members.len() as u32, nodes);
    RfStore {
        stored: members.iter().map(|(_, s)| s.rf).sum(),
        capacity: grid.buffer.capacity_rf,
        max_receive: u64::MAX,
        max_extract: 0,
    }
}

struct ConduitBlock(ConduitKind);

#[mod_api::horizon_part]
impl BlockPart for ConduitBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        if game.is_sneaking() || !super::tools::wrenches(&id) {
            return None;
        }
        let me = event.click.pos;
        let hit = Side::ALL
            .into_iter()
            .find(|&side| game::face(side).normal() == event.click.hit.face)?;
        let kind = self.0;
        let mut state = game.native_with_mod_block_entity(me, |other| load(&other.nbt, kind))?;
        // Only a side with the same conduit beside it can be joined again; `look` closes any other.
        let beside = kind_of(&game.native_block(beside(me, hit))) == Some(kind);
        if beside && state.joint.side(hit) == SideState::Closed {
            state.joint.cycle_side(hit);
        } else if state.joint.is_node() {
            state.joint.toggle_mode();
        } else {
            return Some(InteractionResult::Pass);
        }
        game.native_with_mod_block_entity(me, |other| save(&mut other.nbt, &state));
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ConduitBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let me = event.pos;
        let kind = self.0;
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let mut state = load(&entity.nbt, kind);
        look(&mut game, me, kind, state.liquid.as_ref(), &mut state.joint);
        take_spilt(game.game_time(), kind, me, &mut state);
        for dir in Side::ALL {
            let shown = if state.joint.side(dir) == SideState::Closed {
                "false"
            } else {
                "true"
            };
            if game.native_block_property(me, name(dir)).as_deref() != Some(shown) {
                game.native_set_block_property(me, name(dir), shown);
            }
        }
        save(&mut entity.nbt, &state);
        let mut site = Site {
            me,
            nbt: Some(&mut entity.nbt),
        };
        grid_tick(&mut game, &mut site, kind);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let BlockPos { x, y, z } = event.pos;
        let state = load(&event.entity.nbt, self.0);
        if state.rf == 0 && state.liquid.is_none() {
            return;
        }
        if let Ok(mut spilt) = SPILT.lock() {
            spilt.push(Spilt {
                since: None,
                kind: self.0,
                pos: [x, y, z],
                rf: state.rf,
                liquid: state.liquid,
            });
        }
    }
}

/// An energy conduit's RF port: a neighbour that pushes RF in joins the grid's store.
struct RfPort {
    at: BlockSide,
}

impl RfReceiver for RfPort {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let mut game = Game::at(host, self.at.level);
        let site = Site {
            me: self.at.pos,
            nbt: None,
        };
        rf_store(&mut game, &site)
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let mut game = Game::at(host, self.at.level);
        let mut site = Site {
            me: self.at.pos,
            nbt: None,
        };
        let members = cluster(&mut game, &site);
        if members.is_empty() {
            return 0;
        }
        let nodes = members.iter().filter(|(_, s)| s.joint.is_node()).count() as u32;
        let mut grid = EnergyGrid::new(members.len() as u32, nodes);
        grid.buffer.stored_rf = members.iter().map(|(_, s)| s.rf).sum();
        let accepted = grid.receive(rf, simulate);
        if !simulate && accepted > 0 {
            store_rf(&mut game, &mut site, &members, grid.buffer.stored_rf);
        }
        accepted
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

/// A liquid conduit's port: a pipe or machine that pushes fluid in joins the grid's tank.
struct LiquidPort {
    at: BlockSide,
}

impl FluidConduit for LiquidPort {
    fn connects_fluids(&self, _: &mut dyn ServerHost) -> bool {
        true
    }

    fn fill_fluid(&self, host: &mut dyn ServerHost, fluid_id: &str, amount_mb: u32) -> u32 {
        let mut game = Game::at(host, self.at.level);
        let mut site = Site {
            me: self.at.pos,
            nbt: None,
        };
        let members = cluster(&mut game, &site);
        let Some(mut grid) = liquid_grid(&members) else {
            return 0;
        };
        if grid.tank.fluid_id().is_some_and(|held| held != fluid_id) {
            return 0;
        }
        let fluid = FluidStack::new(fluid_id.to_owned(), amount_mb);
        let accepted = grid.fill(fluid, viscosity_of(fluid_id), false);
        if accepted > 0 {
            store_liquid(&mut game, &mut site, &members, &grid);
        }
        accepted
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [
        ("conduit_energy", ConduitKind::Energy),
        ("conduit_liquid", ConduitKind::Liquid),
    ] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, ConduitBlock(kind)) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
        }
        match kind {
            ConduitKind::Energy => {
                r.block_entity_capability(&RF, &entity, |_, at| Some(Box::new(RfPort { at })));
            }
            ConduitKind::Liquid => {
                r.block_entity_capability(&FLUID_CONDUIT, &entity, |_, at| {
                    Some(Box::new(LiquidPort { at }))
                });
            }
        }
    }
}
