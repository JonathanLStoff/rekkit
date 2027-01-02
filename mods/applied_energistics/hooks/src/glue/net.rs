//! The networks that are running. A network lives with its controller, whose tick runs all of it; between two ticks
//! the players' screens reach it here.

use super::craft::Works;
use super::devices::{Bus, Device, device};
use super::power::STORED;
use super::stores::{self, Held, Outside, World};
use super::{name_of, set_property, side_at};
use ae::assembler::{Chamber, Part, Processors, chamber};
use ae::crafting::{Crafting, Pattern, Place};
use ae::item::{Item, Stack};
use ae::network::{COLORS, Node, Pos, explore};
use ae::power::Power;
use ae::storage::{Store, Stores, cell_bytes, cell_power};
use rekkit_hooks::{Game, machine};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

/// Ticks between two looks at which blocks belong to the network.
const LOOK_EVERY: u32 = 21;
/// Blocks around an access point a terminal works in, and one more for each booster.
const WIRELESS: f64 = 16.0;
/// Units for a craft that is done.
const FINISH: f32 = 3.0;
/// The screens of the network's own, which light up.
pub const SCREENS: [&str; 4] = [
    "access_terminal",
    "crafting_terminal",
    "crafting_monitor",
    "storage_monitor",
];

static NETS: Mutex<Vec<Net>> = Mutex::new(Vec::new());

pub struct Net {
    level: &'static str,
    pub at: Pos,
    /// Its blocks, by name.
    pub blocks: HashMap<Pos, String>,
    pub conflict: bool,
    pub on: bool,
    pub power: Power,
    /// What the controller last saved of it.
    saved: f32,
    pub drain: f32,
    pub crafting: Crafting,
    pub chambers: Vec<Chamber>,
    pub processors: Vec<Processors>,
    pub patterns: Vec<Pattern>,
    held: Vec<Held>,
    /// The drives and chests, their priority, and how many slots for cells they have.
    cells: Vec<(Pos, i32, usize)>,
    /// The storage buses.
    outside: Vec<(Pos, usize, i32, Vec<Item>)>,
    pub buses: Vec<Bus>,
    /// Goes up with every change of what it stores.
    pub version: u64,
    /// Something was built or set: look again.
    pub stale: bool,
    pub ticks: u32,
    seen: i64,
}

/// The stores of a network while something works with them.
pub struct Access<'s, 'a, 'g> {
    pub stores: Stores<'s, World<'a, 'g>>,
    pub world: World<'a, 'g>,
    pub power: &'s mut Power,
    /// What came from outside.
    came: Vec<Stack>,
}

impl Access<'_, '_, '_> {
    pub fn count(&mut self, item: &Item) -> i64 {
        self.stores.count(&mut self.world, item)
    }

    pub fn list(&mut self) -> Vec<Stack> {
        self.stores.list(&mut self.world)
    }

    pub fn room(&mut self, item: &Item, count: i64) -> i64 {
        self.stores.room(&mut self.world, item, count)
    }

    /// Stores items that come from outside, one unit for each, and says how many went.
    pub fn add(&mut self, item: &Item, count: i64) -> i64 {
        let fits = self.room(item, count);
        let paid = self.power.pay_for(fits);
        let went = self.insert(item, paid);
        if went > 0 {
            self.came.push(item.many(went));
        }
        went
    }

    /// Stores items for nothing.
    pub fn insert(&mut self, item: &Item, count: i64) -> i64 {
        if count <= 0 {
            return 0;
        }
        self.stores.insert(&mut self.world, item, count)
    }

    /// Takes up to a stack.
    pub fn extract(&mut self, item: &Item, count: i64) -> i64 {
        self.stores.extract(&mut self.world, item, count)
    }
}

fn nets<R>(f: impl FnOnce(&mut Vec<Net>) -> R) -> R {
    f(&mut NETS.lock().unwrap_or_else(PoisonError::into_inner))
}

pub fn stopped() {
    nets(Vec::clear);
}

/// Something changed at `pos`: its network looks again.
pub fn changed(level: &'static str, pos: Pos) {
    nets(|nets| {
        for net in nets.iter_mut().filter(|n| n.level == level) {
            let near = |b: &Pos| (0..3).map(|i| (b[i] - pos[i]).abs()).sum::<i32>() <= 1;
            net.stale |= net.blocks.keys().any(near);
        }
    });
}

/// Works on the network the block at `pos` belongs to. The network is out of the list meanwhile, so what `f` calls in
/// the world may ask for others.
pub fn with<R>(game: &mut Game, pos: Pos, f: impl FnOnce(&mut Game, &mut Net) -> R) -> Option<R> {
    let (level, now) = (game.level.dimension_id(), game.game_time());
    let mut net = nets(|nets| {
        nets.retain(|n| n.level != level || (now - n.seen).abs() < 100);
        let i = nets
            .iter()
            .position(|n| n.level == level && n.blocks.contains_key(&pos))?;
        Some(nets.swap_remove(i))
    })?;
    let out = f(game, &mut net);
    nets(|nets| nets.push(net));
    Some(out)
}

/// Whether the network at `pos` runs.
pub fn is_on(game: &Game, pos: Pos) -> bool {
    let level = game.level.dimension_id();
    nets(|nets| {
        let net = nets
            .iter()
            .find(|n| n.level == level && n.blocks.contains_key(&pos));
        net.is_some_and(|n| n.on && (game.game_time() - n.seen).abs() < 100)
    })
}

/// Adds power to the controller at `at`, and says how much was too much.
pub fn charge(level: &'static str, at: Pos, units: f32) -> f32 {
    nets(|nets| {
        let net = nets.iter_mut().find(|n| n.level == level && n.at == at);
        match net {
            None => units,
            Some(net) if net.conflict => units,
            Some(net) => net.power.add(units),
        }
    })
}

/// How much more power the controller takes, and how much it holds at most.
pub fn wants(level: &'static str, at: Pos) -> Option<[f32; 2]> {
    nets(|nets| {
        let net = nets.iter().find(|n| n.level == level && n.at == at)?;
        (!net.conflict).then(|| [net.power.wanted(), net.power.max()])
    })
}

/// A tick of the controller at `at`; `stored` is what it had saved. Gives back what to save.
pub fn run(game: &mut Game, at: Pos, stored: f32) -> f32 {
    let level = game.level.dimension_id();
    let found = nets(|nets| {
        let i = nets.iter().position(|n| n.level == level && n.at == at)?;
        Some(nets.swap_remove(i))
    });
    // A controller that saved something else is another one, in the place of the first.
    let same = found.filter(|net| net.saved == stored);
    let mut net = same.unwrap_or_else(|| Net::new(level, at, stored));
    net.tick(game);
    let stored = net.power.stored;
    net.saved = stored;
    nets(|nets| nets.push(net));
    stored
}

/// How far the bar on the controller's front goes, from 0 to 5.
pub fn level(game: &Game, at: Pos) -> u8 {
    let level = game.level.dimension_id();
    nets(|nets| {
        let net = nets.iter().find(|n| n.level == level && n.at == at);
        let part = net.map_or(0.0, |n| n.power.stored / n.power.max());
        (part * 5.0).ceil().clamp(0.0, 5.0) as u8
    })
}

/// Counts the changes of what the network at `pos` stores; 0 without a network.
pub fn version(game: &Game, pos: Pos) -> u64 {
    let level = game.level.dimension_id();
    nets(|nets| {
        let net = nets
            .iter()
            .find(|n| n.level == level && n.blocks.contains_key(&pos));
        net.map_or(0, |n| n.version)
    })
}

/// Works with the cell of the chest at `pos` alone, on the network's power or on its own.
pub fn chest<R>(
    game: &mut Game,
    pos: Pos,
    f: impl FnOnce(&mut Access<'_, '_, '_>) -> R,
) -> Option<R> {
    let mut held = Vec::new();
    stores::refresh(game, &mut held, &[(pos, 1, 1)]);
    if held.is_empty() {
        return None;
    }
    let shared = is_on(game, pos);
    let mut power = if shared {
        with(game, pos, |_, net| std::mem::take(&mut net.power))?
    } else {
        let stored = game.native_with_mod_block_entity(pos, |e| {
            machine::get::<f32>(&e.nbt, STORED).unwrap_or(0.0)
        })?;
        Power::with(stored)
    };
    let out = power.has(f32::MIN_POSITIVE).then(|| {
        let mut access = Access {
            stores: Stores::new(vec![Box::new(&mut held[0].cell)]),
            world: World(game),
            power: &mut power,
            came: Vec::new(),
        };
        f(&mut access)
    });
    let changed = stores::flush(game, &mut held);
    if shared {
        with(game, pos, |_, net| {
            net.power = power;
            net.version += u64::from(changed);
        });
    } else {
        game.native_with_mod_block_entity(pos, |e| {
            machine::put(&mut e.nbt, STORED, &power.stored);
        });
    }
    out
}

/// The block at `pos` as a network sees it; `dark`: also a dark cable that is off.
pub fn node(game: &Game, pos: Pos, dark: bool) -> Option<Node> {
    let id = game.native_block(pos);
    let name = name_of(&id)?;
    let property = |key: &str| game.native_block_property(pos, key);
    let is = |key: &str| property(key).as_deref() == Some("true");
    let color = || {
        COLORS
            .iter()
            .position(|c| Some(*c) == property("color").as_deref())
    };
    let mut node = Node::default();
    match name {
        "cable" => node.cable = true,
        "dark_cable" => {
            if !dark && !is("lit") {
                return None;
            }
            node.cable = true;
            node.color = color();
        }
        "controller" => node.controller = true,
        "import_bus" | "export_bus" | "storage_bus" | "level_emitter" => {
            node.color = color();
            node.tip = side_at(game, pos);
            node.drain = 1.0;
        }
        "access_terminal" | "crafting_terminal" | "crafting_monitor" | "storage_monitor" => {
            node.color = color();
            node.drain = 1.0;
        }
        "interface" | "io_port" => node.drain = 1.0,
        "pattern_provider" | "crafting_cpu" => node.drain = f32::from(u8::from(is("complete"))),
        "heat_vent" | "containment_wall" => {}
        "drive" => node.drain = 2.0 + cells_drain(game, pos),
        "chest" => node.drain = if is("cell") { 3.0 } else { 1.0 },
        "wireless_access_point" => {
            let boosters = game.item_slot(pos, 0).map_or(0, |s| s.count());
            node.drain = 1.0 + (boosters / 2) as f32;
        }
        _ => {
            let color = name.strip_suffix("_cable")?;
            node.color = Some(COLORS.iter().position(|c| *c == color)?);
            node.cable = true;
        }
    }
    Some(node)
}

/// What the cells in the block at `pos` cost each tick.
fn cells_drain(game: &Game, pos: Pos) -> f32 {
    let slots = game.item_slots(pos);
    let ids = slots.iter().flatten().map(|s| game.item_id(s.item()));
    ids.filter_map(|id| Some(cell_power(cell_bytes(name_of(&id)?)?)))
        .sum()
}

impl Net {
    fn new(level: &'static str, at: Pos, stored: f32) -> Self {
        Self {
            level,
            at,
            blocks: HashMap::from([(at, "controller".into())]),
            conflict: false,
            on: false,
            power: Power::with(stored),
            saved: stored,
            drain: 0.0,
            crafting: Crafting::default(),
            chambers: Vec::new(),
            processors: Vec::new(),
            patterns: Vec::new(),
            held: Vec::new(),
            cells: Vec::new(),
            outside: Vec::new(),
            buses: Vec::new(),
            version: 1,
            stale: true,
            ticks: 0,
            seen: 0,
        }
    }

    /// The blocks with this name.
    pub fn all(&self, name: &str) -> Vec<Pos> {
        let mut all: Vec<Pos> = self
            .blocks
            .iter()
            .filter(|(_, n)| *n == name)
            .map(|(p, _)| *p)
            .collect();
        all.sort_unstable();
        all
    }

    /// Which of the pattern providers in chambers the one at `at` is, and how many there are.
    pub fn providers(&self, at: Pos) -> (usize, usize) {
        let mut all = self.chambers.iter().flat_map(|c| &c.providers);
        let count = all.clone().count();
        (all.position(|p| *p == at).unwrap_or(0), count)
    }

    /// The first provider of the chamber that the block at `pos` belongs to; a provider is its own.
    pub fn provider_of(&self, pos: Pos) -> Option<Pos> {
        let of = |c: &&Chamber| c.shell.contains(&pos) || c.providers.contains(&pos);
        let chamber = self.chambers.iter().find(of)?;
        let own = chamber.providers.iter().find(|p| **p == pos);
        own.or(chamber.providers.first()).copied()
    }

    pub fn provider_after(&self, at: Pos, next: bool) -> Option<Pos> {
        let (page, of) = self.providers(at);
        let page = super::windows::turned(page, of, next);
        let mut all = self.chambers.iter().flat_map(|c| &c.providers);
        all.nth(page).copied()
    }

    /// Whether the player is close enough to one of its access points for a wireless terminal.
    pub fn reaches(&self, game: &Game, from: [f64; 3]) -> bool {
        self.all("wireless_access_point").into_iter().any(|at| {
            let boosters = game.item_slot(at, 0).map_or(0, |s| s.count());
            let range = WIRELESS + f64::from(boosters);
            let far: f64 = (0..3)
                .map(|i| (from[i] - f64::from(at[i]) - 0.5).powi(2))
                .sum();
            far <= range * range
        })
    }

    fn tick(&mut self, game: &mut Game) {
        self.seen = game.game_time();
        self.ticks = self.ticks.wrapping_add(1);
        if self.stale || self.ticks.is_multiple_of(LOOK_EVERY) {
            self.look(game);
        }
        let on = !self.conflict && self.power.tick(self.drain);
        if self.conflict {
            self.power.stored = 0.0;
        }
        if on != self.on {
            self.on = on;
            self.version += 1;
            self.light(game);
        }
        if on {
            for processors in &mut self.processors {
                if self.power.take(FINISH * processors.finishing() as f32) {
                    processors.cycle();
                }
            }
            self.craft(game);
            self.run_devices(game);
        }
    }

    fn craft(&mut self, game: &mut Game) {
        if self.crafting.is_idle() {
            return;
        }
        let mut crafting = std::mem::take(&mut self.crafting);
        let patterns = std::mem::take(&mut self.patterns);
        let mut processors = std::mem::take(&mut self.processors);
        let buses = std::mem::take(&mut self.buses);
        let at = self.at;
        self.storage(game, |access| {
            crafting.tick(&mut Works {
                access,
                patterns: &patterns,
                processors: &mut processors,
                buses: &buses,
                at,
            });
        });
        self.crafting = crafting;
        self.patterns = patterns;
        self.processors = processors;
        self.buses = buses;
    }

    /// Opens every store for `f`, then writes back what changed.
    pub fn storage<R>(
        &mut self,
        game: &mut Game,
        f: impl FnOnce(&mut Access<'_, '_, '_>) -> R,
    ) -> R {
        stores::refresh(game, &mut self.held, &self.cells);
        let outside: Vec<Outside> = self
            .outside
            .iter()
            .filter_map(|(pos, side, priority, filter)| {
                Outside::new(game, *pos, *side, *priority, filter.clone())
            })
            .collect();
        let mut all: Vec<Box<dyn Store<World<'_, '_>> + '_>> = Vec::new();
        for held in &mut self.held {
            all.push(Box::new(&mut held.cell));
        }
        for one in outside {
            all.push(Box::new(one));
        }
        let mut access = Access {
            stores: Stores::new(all),
            world: World(game),
            power: &mut self.power,
            came: Vec::new(),
        };
        let out = f(&mut access);
        let came = std::mem::take(&mut access.came);
        drop(access);
        for stack in &came {
            self.crafting.arrived(stack);
        }
        if stores::flush(game, &mut self.held) || !came.is_empty() {
            self.version += 1;
        }
        out
    }

    /// Finds its blocks again, and what they are set to.
    fn look(&mut self, game: &mut Game) {
        self.stale = false;
        let grid = explore(self.at, &mut |pos| node(game, pos, false));
        self.conflict = grid.controllers != 1;
        self.drain = grid.drain;
        let name = |pos: &Pos| name_of(&game.native_block(*pos)).unwrap_or("").to_string();
        let blocks: HashMap<Pos, String> = grid.blocks.iter().map(|p| (*p, name(p))).collect();
        if blocks.len() != self.blocks.len() {
            self.version += 1;
        }
        self.blocks = blocks;
        let settings = |game: &mut Game, all: Vec<Pos>| -> Vec<(Pos, Device)> {
            all.into_iter().map(|p| (p, device(game, p))).collect()
        };
        self.cells.clear();
        for (name, slots) in [("drive", 10), ("chest", 1)] {
            let found = settings(game, self.all(name)).into_iter();
            self.cells
                .extend(found.map(|(p, d)| (p, d.priority, slots)));
        }
        self.outside = settings(game, self.all("storage_bus"))
            .into_iter()
            .filter_map(|(p, d)| Some((p, side_at(game, p)?, d.priority, d.filter())))
            .collect();
        self.look_at_buses(game);
        self.look_at_chambers(game);
        self.look_for_patterns(game);
        self.light(game);
    }

    fn look_at_chambers(&mut self, game: &mut Game) {
        let part = |pos: Pos| {
            Some(match self.blocks.get(&pos)?.as_str() {
                "containment_wall" => Part::Wall,
                "heat_vent" => Part::Vent,
                "crafting_cpu" => Part::Processor,
                "pattern_provider" => Part::Provider,
                _ => return None,
            })
        };
        let mut chambers: Vec<Chamber> = Vec::new();
        for provider in self.all("pattern_provider") {
            if chambers.iter().any(|c| c.providers.contains(&provider)) {
                continue;
            }
            chambers.extend(chamber(provider, &part));
        }
        let of = |pos: &Pos| {
            let inside = |c: &&Chamber| c.providers.contains(pos) || c.shell.contains(pos);
            chambers.iter().find(inside)
        };
        for (pos, name) in &self.blocks {
            let turns = matches!(name.as_str(), "containment_wall" | "heat_vent");
            if !turns && !matches!(name.as_str(), "crafting_cpu" | "pattern_provider") {
                continue;
            }
            let found = of(pos);
            set_property(game, *pos, "complete", &found.is_some().to_string());
            if let Some(c) = found.filter(|_| turns) {
                let between = |i: &usize| c.min[*i] < pos[*i] && pos[*i] < c.max[*i];
                // Along an edge; upright on a wall.
                let axis = [1, 0, 2].into_iter().find(between).unwrap_or(1);
                set_property(game, *pos, "axis", ["x", "y", "z"][axis]);
            }
        }
        // A chamber that stays keeps its busy processors.
        let mut old: HashMap<Pos, Processors> = std::mem::take(&mut self.chambers)
            .into_iter()
            .map(|c| c.min)
            .zip(std::mem::take(&mut self.processors))
            .collect();
        for c in &chambers {
            let mut processors = old.remove(&c.min).unwrap_or_default();
            processors.all = c.processors;
            self.processors.push(processors);
        }
        self.chambers = chambers;
    }

    fn look_for_patterns(&mut self, game: &Game) {
        let mut patterns = Vec::new();
        for (number, c) in self.chambers.iter().enumerate() {
            for provider in &c.providers {
                patterns.extend(super::craft::patterns(
                    game,
                    *provider,
                    0..54,
                    Place::Chamber(number),
                ));
            }
        }
        for interface in self.all("interface") {
            patterns.extend(super::craft::patterns(
                game,
                interface,
                super::devices::PATTERNS,
                Place::Interface(interface),
            ));
        }
        self.patterns = patterns;
    }

    fn light(&self, game: &mut Game) {
        for (pos, name) in &self.blocks {
            if SCREENS.contains(&name.as_str()) {
                set_property(game, *pos, "powered", &self.on.to_string());
            }
        }
    }
}
