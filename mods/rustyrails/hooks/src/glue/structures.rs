//! RustyRails's multiblock structures: finds them, links every block to its master, and answers for them.
//!
//! A block that changed is queued with `changed`; its level's tick looks at the queue. A structure
//! forms when all of it is loaded and matches; when a block of it is gone the rest is unlinked.

use mod_api::fluid_util::interact_with_fluid_handler;
use mod_api::*;
use rail::factory::{BlastFurnace, RockCrusher};
use rail::rail::Pos;
use rail::structure::{self, Kind, Part, Structure};
use rekkit_hooks::game::face;
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::sync::{Mutex, PoisonError};

/// Blocks whose surroundings changed, with their dimension, to be looked at when its level ticks.
static QUEUE: Mutex<Vec<(LevelDimension, Pos)>> = Mutex::new(Vec::new());
const LINK: &str = "link";

/// What each block of a structure keeps in its block entity under `link`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub kind: Kind,
    pub master: Pos,
    pub origin: Pos,
    pub size: Pos,
    pub part: Part,
}

/// Our block names, without the namespace, that the structure search knows.
const OURS: [&str; 13] = [
    "tank_iron_wall",
    "tank_iron_gauge",
    "tank_iron_valve",
    "boiler_firebox_solid",
    "boiler_firebox_liquid",
    "boiler_tank_pressure_low",
    "boiler_tank_pressure_high",
    "coke_oven",
    "blast_furnace",
    "steam_oven",
    "rock_crusher",
    "tank_water",
    "turbine",
];

/// The machine a `rustyrails:` block name belongs to.
pub fn kind_of(name: &str) -> Option<Kind> {
    let name = name.strip_prefix("rustyrails:")?;
    Some(match name {
        "coke_oven" => Kind::CokeOven,
        "blast_furnace" => Kind::BlastFurnace,
        "steam_oven" => Kind::SteamOven,
        "rock_crusher" => Kind::RockCrusher,
        "tank_water" => Kind::WaterTank,
        "turbine" => Kind::Turbine,
        "tank_iron_wall" | "tank_iron_gauge" | "tank_iron_valve" => Kind::IronTank,
        "boiler_firebox_solid"
        | "boiler_firebox_liquid"
        | "boiler_tank_pressure_low"
        | "boiler_tank_pressure_high" => Kind::Boiler,
        _ => return None,
    })
}

/// The id the structure search compares: ours without a namespace, and `air` or `lava` for those.
fn search_id(full: &str) -> Option<&'static str> {
    if let Some(name) = full.strip_prefix("rustyrails:") {
        return OURS.iter().copied().find(|ours| *ours == name);
    }
    match full {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Some("air"),
        "minecraft:lava" => Some("lava"),
        _ => None,
    }
}

/// The structure of `kind` that holds `pos`. `Err` while a block it reads is not loaded.
fn search(game: &Game<'_>, kind: Kind, pos: Pos) -> Result<Option<Structure>, ()> {
    let unloaded = Cell::new(false);
    let block_at = |at: Pos| {
        if !game.is_loaded(at) {
            unloaded.set(true);
            return None;
        }
        search_id(&game.native_block(at))
    };
    let found = structure::find(kind, &block_at, pos);
    if unloaded.get() { Err(()) } else { Ok(found) }
}

/// Whether the structure `held` belongs to still stands where it was. `Err` while it is not known.
fn stands(game: &Game<'_>, held: &Link) -> Result<bool, ()> {
    Ok(search(game, held.kind, held.master)?.is_some_and(|s| s.origin == held.origin))
}

/// The link of the block at `pos`, if it has one.
pub fn link(game: &mut Game, pos: Pos) -> Option<Link> {
    game.native_with_mod_block_entity(pos, |other| machine::get::<Link>(&other.nbt, LINK))
        .flatten()
}

/// The link of the block at `pos`, while its structure stands. Every change of a block queues the
/// ones beside it, so the links themselves tell: no search, as machines and hoppers ask each tick.
pub fn master(game: &mut Game, pos: Pos) -> Option<Link> {
    let held = link(game, pos)?;
    let own = link(game, held.master)?;
    (own.origin == held.origin && own.kind == held.kind).then_some(held)
}

/// Every block of `held`'s structure that still keeps its link, with that link.
fn linked(game: &mut Game, held: &Link) -> Vec<(Pos, Link)> {
    let [x, y, z] = held.origin;
    let [w, h, d] = held.size;
    let mut found = Vec::new();
    for dx in 0..w {
        for dy in 0..h {
            for dz in 0..d {
                let at = [x + dx, y + dy, z + dz];
                let same = |other: &Link| other.origin == held.origin && other.kind == held.kind;
                if let Some(other) = link(game, at).filter(same) {
                    found.push((at, other));
                }
            }
        }
    }
    found
}

/// Every block of `held`'s structure.
pub fn blocks(game: &mut Game, held: &Link) -> Vec<Pos> {
    linked(game, held).into_iter().map(|(at, _)| at).collect()
}

/// Sets a state property of the block at `at`, if the block has it.
fn set_prop(game: &mut Game, at: Pos, key: &str, value: &str) {
    if game.native_block_property(at, key).is_some() {
        game.native_set_block_property(at, key, value);
    }
}

/// Links every block of `s` to it and sets its `part`. Returns the masters of the structures those
/// blocks were linked to before, so that they are looked at again.
fn form(game: &mut Game, s: &Structure) -> Vec<Pos> {
    let mut left_behind = Vec::new();
    // A steam oven's blocks all face the way its master does.
    let facing = game.native_block_property(s.master, "facing");
    for at in s.blocks() {
        let part = s.part(at);
        if let (Kind::SteamOven, Some(facing)) = (s.kind, &facing) {
            set_prop(game, at, "facing", facing);
        }
        if let Some(before) = link(game, at).filter(|b| b.origin != s.origin || b.kind != s.kind) {
            left_behind.push(before.master);
        }
        let held = Link {
            kind: s.kind,
            master: s.master,
            origin: s.origin,
            size: s.size,
            part,
        };
        let linked = game
            .native_with_mod_block_entity(at, |other| machine::put(&mut other.nbt, LINK, &held));
        if linked != Some(true) {
            continue;
        }
        if s.kind == Kind::IronTank && at != s.master {
            // `TileTankIron#onPatternLock`: a tank that is not the master holds no liquid.
            game.native_with_mod_block_entity(at, |other| other.nbt.remove(&"fluids".into()));
        }
        let value = match (s.kind, part) {
            (Kind::CokeOven | Kind::BlastFurnace, Part::Window) => "wall",
            (Kind::SteamOven, _) => steam_front(game, s, at),
            (Kind::IronTank, _) => iron_part(game, at),
            _ => "none",
        };
        set_prop(game, at, "part", value);
    }
    left_behind
}

/// The steam oven's front sprite at `at`: `front_a` and `front_b` on the top row of the front,
/// `front_c` and `front_d` below, the first one on the lower side of the row. `none` off the front.
/// Shortcut: the left and right order is from the axes, not checked against the model in game.
fn steam_front(game: &Game, s: &Structure, at: Pos) -> &'static str {
    let cells = s.blocks();
    let low = |axis: usize| cells.iter().map(|c| c[axis]).min().unwrap_or(0);
    let high = |axis: usize| cells.iter().map(|c| c[axis]).max().unwrap_or(0);
    let facing = game.native_block_property(s.master, "facing");
    let (across, on_front) = match facing.as_deref() {
        Some("north") => (0, at[2] == low(2)),
        Some("south") => (0, at[2] == high(2)),
        Some("west") => (2, at[0] == low(0)),
        Some("east") => (2, at[0] == high(0)),
        _ => return "none",
    };
    if !on_front {
        return "none";
    }
    let top = at[1] == high(1);
    // Seen from outside, the lower coordinate is on the left on the south and west sides only.
    let mirrored = matches!(facing.as_deref(), Some("north" | "east"));
    let right = (at[across] == high(across)) != mirrored;
    match (top, right) {
        (true, false) => "front_a",
        (true, true) => "front_b",
        (false, false) => "front_c",
        (false, true) => "front_d",
    }
}

/// An iron tank's sprite at `at`: a valve is `inner`; a gauge joins the gauges above and below it
/// (`gauge_both`, `gauge_above`, `gauge_below`), else `edge`. The wall has no `part`.
/// shortcut: the names are read from the blockstate, the sprite-to-name match is not checked in game.
fn iron_part(game: &Game, at: Pos) -> &'static str {
    match game.native_block(at).as_str() {
        "rustyrails:tank_iron_valve" => "inner",
        "rustyrails:tank_iron_gauge" => {
            let [x, y, z] = at;
            let gauge = |y: i32| game.native_block([x, y, z]) == "rustyrails:tank_iron_gauge";
            match (gauge(y + 1), gauge(y - 1)) {
                (true, true) => "gauge_both",
                (true, false) => "gauge_above",
                (false, true) => "gauge_below",
                (false, false) => "edge",
            }
        }
        _ => "none",
    }
}

/// The link in a block entity's own saved compound. An own tick finds no entity at its position,
/// so it reads its link from there.
pub fn own(nbt: &Compound) -> Option<Link> {
    machine::get::<Link>(nbt, LINK)
}

/// Puts the blast furnace's lava in its two centre cells while it burns, in cells that are empty,
/// and takes it away when it stops. Its structure accepts lava in those cells.
pub fn lava(game: &mut Game, held: &Link, burning: bool) {
    if held.kind != Kind::BlastFurnace {
        return;
    }
    let [x, y, z] = held.origin;
    for at in [[x + 2, y + 2, z + 2], [x + 2, y + 3, z + 2]] {
        match (burning, game.native_block(at).as_str()) {
            (true, "minecraft:air") => {
                game.set_block(at, "minecraft:lava");
            }
            (false, "minecraft:lava") => {
                game.set_block(at, "minecraft:air");
            }
            _ => {}
        }
    }
}

/// Clears the links of a structure that no longer stands. Its master's items fall on the ground
/// there, and its tanks and state are lost. A master that was itself broken has no block entity
/// left, and the engine scatters its slots when the entity goes, so nothing is dropped twice.
fn unform(game: &mut Game, held: &Link) {
    lava(game, held, false);
    let cells = linked(game, held);
    // Only the inventory multiblocks drop their items when they break (`TileMultiBlockInventory#onMasterReset`);
    // the tanks keep theirs (`TileMultiBlock#onMasterReset` is empty, `TileTank` does not override it).
    let drops = matches!(
        held.kind,
        Kind::CokeOven | Kind::BlastFurnace | Kind::SteamOven | Kind::RockCrusher
    );
    if drops && cells.iter().any(|(at, _)| *at == held.master) {
        for (slot, stack) in game.item_slots(held.master).into_iter().enumerate() {
            let Some(stack) = stack else { continue };
            let stack = game.stack(&stack);
            if game.set_item_slot(held.master, slot as u32, None) {
                game.pop_resource(held.master, stack);
            }
        }
    }
    for (at, _) in cells {
        game.native_with_mod_block_entity(at, |other| {
            other.nbt.remove(&LINK.into());
            if at != held.master {
                return;
            }
            // `TileBlastFurnace#onMasterReset`: the cook and burn counters go back to 0.
            // `TileRockCrusher#onMasterReset`: a new power provider, so MJ is empty and progress is 0.
            match held.kind {
                Kind::BlastFurnace => {
                    let mut state = machine::load::<BlastFurnace>(&other.nbt).unwrap_or_default();
                    state.cook = 0;
                    state.burn = 0;
                    state.burn_total = 0;
                    machine::store(&mut other.nbt, &state);
                }
                Kind::RockCrusher => {
                    other.nbt.remove(&super::mills::POWER.into());
                    let mut state = machine::load::<RockCrusher>(&other.nbt).unwrap_or_default();
                    state.progress = 0;
                    machine::store(&mut other.nbt, &state);
                }
                _ => {}
            }
        });
        set_prop(game, at, "part", "none");
        set_prop(game, at, "lit", "false");
    }
}

/// Looks at the block at `at`: forms the structure it completes, or unlinks the one it no longer
/// keeps. `Err` while a block it needs is not loaded.
fn look(game: &mut Game, at: Pos) -> Result<Vec<Pos>, ()> {
    if !game.is_loaded(at) {
        return Err(());
    }
    if let Some(held) = link(game, at) {
        if stands(game, &held)? {
            return Ok(Vec::new());
        }
        unform(game, &held);
    }
    let Some(kind) = kind_of(&game.native_block(at)) else {
        return Ok(Vec::new());
    };
    Ok(match search(game, kind, at)? {
        Some(s) => form(game, &s),
        None => Vec::new(),
    })
}

/// Queues the block at `at` to be looked at when its level's tick ends.
pub fn changed(dimension: LevelDimension, at: Pos) {
    let one = (dimension, at);
    let mut queue = QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    if !queue.contains(&one) {
        queue.push(one);
    }
}

/// Looks at the queued blocks of this level once; the ones not yet known wait for the next tick.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut game = Game::at(host, level);
    let own = game.level.dimension_id().to_owned();
    let due: Vec<(LevelDimension, Pos)> = QUEUE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extract_if(.., |(dimension, _)| dimension.key().id() == own)
        .collect();
    let mut again = Vec::new();
    for (dimension, at) in due {
        match look(&mut game, at) {
            Ok(masters) => again.extend(masters.into_iter().map(|m| (dimension, m))),
            Err(()) => again.push((dimension, at)),
        }
    }
    QUEUE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extend(again);
}

pub fn stopped() {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// Sets a state property on the window blocks of `held`'s structure.
pub fn show(game: &mut Game, held: &Link, property: &str, value: &str) {
    for (at, other) in linked(game, held) {
        if other.part == Part::Window {
            set_prop(game, at, property, value);
        }
    }
}

/// The master of the structure `at` belongs to. None when `at` is the master itself, which answers
/// with its own handler, or when there is no whole structure.
fn master_of(host: &mut dyn ServerHost, at: &BlockSide) -> Option<Pos> {
    let mut game = Game::at(host, at.level);
    let held = master(&mut game, at.pos)?;
    (held.master != at.pos).then_some(held.master)
}

/// The master's own handler, limited to the slots or tanks of one side.
struct Forward<R: 'static> {
    own: Capability<dyn ResourceHandler<R>>,
    allowed: &'static [usize],
    /// Whether the tanks may give out what they hold (false: fill only).
    drain: bool,
}

/// Takes nothing and gives nothing: the handler of a block of a tank that refuses this resource.
struct Refuse;

impl<R: 'static> ResourceHandler<R> for Refuse {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        0
    }

    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<R> {
        None
    }

    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        0
    }

    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &R) -> u32 {
        0
    }

    fn insert(&self, _: &mut dyn ServerHost, _: &Transaction, _: usize, _: &R, _: u32) -> u32 {
        0
    }

    fn extract(&self, _: &mut dyn ServerHost, _: &Transaction, _: usize, _: &R, _: u32) -> u32 {
        0
    }
}

/// The refusing handler, for `block_entity_capability_before_game`.
pub fn refuse<R: 'static>() -> Box<dyn ResourceHandler<R>> {
    Box::new(Refuse)
}

impl<R: 'static> Forward<R> {
    fn allows(&self, index: usize) -> bool {
        self.allowed.contains(&index)
    }
}

impl<R: 'static> ResourceHandler<R> for Forward<R> {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<R> {
        if self.allows(index) {
            self.own.resource(host, index)
        } else {
            None
        }
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if self.allows(index) {
            self.own.amount(host, index)
        } else {
            0
        }
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &R) -> u32 {
        if self.allows(index) {
            self.own.capacity(host, index, resource)
        } else {
            0
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &R,
        amount: u32,
    ) -> u32 {
        if !self.allows(index) {
            return 0;
        }
        self.own.insert(host, tx, index, resource, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &R,
        amount: u32,
    ) -> u32 {
        if !self.allows(index) || !self.drain {
            return 0;
        }
        self.own.extract(host, tx, index, resource, amount)
    }
}

/// Forwards the items of each machine block of `kind` to its master's, for the slots of each side.
pub fn offer_items(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    slots_of_side: fn(Option<Direction>) -> &'static [usize],
) {
    r.block_entity_capability_before_game(&ITEMS, kind, move |host, at| {
        let master = master_of(host, &at)?;
        let own = at.level.capability(host, &ITEMS, master, at.side)?;
        Some(Box::new(Forward {
            own,
            allowed: slots_of_side(at.side),
            drain: true,
        }))
    });
}

/// Forwards the fluids of each machine block of `kind` to its master's, for the tanks of each side.
pub fn offer_fluids(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    tanks_of_side: fn(Option<Direction>) -> &'static [usize],
) {
    forward_fluids(r, kind, tanks_of_side, true);
}

/// As `offer_fluids`, but the master's liquid is only filled from outside, never drained.
pub fn offer_inflow(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    tanks_of_side: fn(Option<Direction>) -> &'static [usize],
) {
    forward_fluids(r, kind, tanks_of_side, false);
}

fn forward_fluids(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    tanks_of_side: fn(Option<Direction>) -> &'static [usize],
    drain: bool,
) {
    r.block_entity_capability_before_game(&FLUIDS, kind, move |host, at| {
        let master = master_of(host, &at)?;
        let own = at.level.capability(host, &FLUIDS, master, at.side)?;
        Some(Box::new(Forward {
            own,
            allowed: tanks_of_side(at.side),
            drain,
        }))
    });
}

/// An iron tank's valve: forwards to the master's tank, and gives out only from the bottom two
/// layers (`TileTankIronValve#drain`: the valve's height above the pattern's bottom is at most 1).
/// Refuses where no whole structure stands.
pub fn offer_valves(r: &mut dyn Registrar, kind: &BlockEntityTypeKey) {
    r.block_entity_capability_before_game(&FLUIDS, kind, move |host, at| {
        let mut game = Game::at(host, at.level);
        let Some(held) = master(&mut game, at.pos) else {
            return Some(refuse());
        };
        if held.master == at.pos {
            return None;
        }
        let drain = at.pos[1] - held.origin[1] <= 1;
        let own = at.level.capability(host, &FLUIDS, held.master, at.side)?;
        Some(Box::new(Forward {
            own,
            allowed: &[0],
            drain,
        }))
    });
}

/// A tank block that takes no liquid from pipes (`TileTankIronWall`, `TileTankIronGauge` have no
/// fill). The master itself keeps its own tank, so the valves can reach it.
pub fn offer_nothing(r: &mut dyn Registrar, kind: &BlockEntityTypeKey) {
    r.block_entity_capability_before_game(&FLUIDS, kind, move |host, at| {
        let mut game = Game::at(host, at.level);
        match master(&mut game, at.pos) {
            Some(held) if held.master == at.pos => None,
            _ => Some(refuse()),
        }
    });
}

/// A click with nothing in hand: the master's screen, unless sneaking or no whole structure.
pub fn open_empty(
    host: &mut dyn ServerHost,
    event: &mut UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.click.player)?;
    let level = player.level(host)?;
    let master = {
        let mut game = Game::at(host, level).with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        master(&mut game, event.click.pos)?.master
    };
    Game::at(host, level)
        .open_menu(master, player)
        .then_some(InteractionResult::Success)
}

/// A held bucket fills or drains the master's tank; otherwise the master's screen opens. Passes
/// when sneaking or when there is no whole structure.
pub fn click(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    // The client clicks once more with the other hand after a block answered.
    if click.hand != Hand::Main {
        return None;
    }
    let player = host.player(click.player)?;
    let level = player.level(host)?;
    let master = {
        let mut game = Game::at(host, level).with_player(click.player, None);
        if game.is_sneaking() {
            return None;
        }
        master(&mut game, click.pos)?.master
    };
    let side = Some(face(rekkit_core::side::Direction::Up));
    if interact_with_fluid_handler(host, player, click.hand, level, master, side) {
        return Some(InteractionResult::Success);
    }
    Game::at(host, level)
        .open_menu(master, player)
        .then_some(InteractionResult::Success)
}
