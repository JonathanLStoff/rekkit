//! The factory machines (`forestry/factory/tiles`): what one tick does to a machine's slots, tanks and energy.
//! The engine glue copies them in, calls `Machine::tick` and writes them back.

pub mod crates;
pub mod recipes;
pub mod worktable;

use recipes::{Carpenter, Centrifuge, Squeeze, Still};
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::ItemStack;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
use std::ops::Range;

pub use rekkit_core::inventory::ItemStack as Held;

pub type Slots = Vec<Option<ItemStack>>;

/// `energy.demand.modifier` of the normal mode: every store and every cost is this much bigger.
pub const DEMAND: (i32, i32) = (3, 2);
/// `TilePowered.WORK_TICK_INTERVAL`.
const INTERVAL: i64 = 5;
/// How often a machine moves fluid between its tanks and its containers, and looks its recipe up.
const EXCHANGE: i64 = 20;
pub const MAX_HEAT: i32 = 5000;
const MEAD_FROM: &str = "forestry:honeydew";

/// `EnergyManager.scaleForDifficulty`.
pub const fn scaled(rf: i32) -> i32 {
    (rf * DEMAND.0 + DEMAND.1 / 2) / DEMAND.1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bottler,
    Carpenter,
    Centrifuge,
    Fermenter,
    Moistener,
    Squeezer,
    Still,
    Raintank,
    Fabricator,
    Rainmaker,
}

/// Which way a tank is open to pipes (`TankManager`'s tank modes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    Both,
    In,
    Out,
    Closed,
}

pub struct TankSpec {
    pub mb: u32,
    pub open: Open,
    /// What it may hold; empty for anything.
    pub filter: &'static [&'static str],
}

pub struct Spec {
    pub name: &'static str,
    pub slots: usize,
    /// The slots a pipe may fill, by the same rules as a player.
    pub inputs: Range<usize>,
    pub more_inputs: &'static [usize],
    pub outputs: &'static [usize],
    pub tanks: &'static [TankSpec],
    /// (RF a push may bring, RF stored) before the mode's scale; none for a machine without energy.
    pub energy: Option<(i32, i32)>,
}

const fn tank(mb: u32, open: Open, filter: &'static [&'static str]) -> TankSpec {
    TankSpec { mb, open, filter }
}

const WATER: &[&str] = &["minecraft:water"];
const BREWED: &[&str] = &["forestry:fluid_biomass", "forestry:fluid_short_mead"];

impl Kind {
    pub const ALL: [Self; 10] = [
        Self::Bottler,
        Self::Carpenter,
        Self::Centrifuge,
        Self::Fermenter,
        Self::Moistener,
        Self::Squeezer,
        Self::Still,
        Self::Raintank,
        Self::Fabricator,
        Self::Rainmaker,
    ];

    pub const fn spec(self) -> &'static Spec {
        match self {
            Self::Bottler => {
                const {
                    &Spec {
                        name: "bottler",
                        slots: 3,
                        inputs: 0..1,
                        more_inputs: &[2],
                        outputs: &[1],
                        tanks: &[tank(10_000, Open::Both, &[])],
                        energy: Some((1100, 4000)),
                    }
                }
            }
            Self::Carpenter => {
                const {
                    &Spec {
                        name: "carpenter",
                        slots: 30,
                        inputs: 11..30,
                        more_inputs: &[9],
                        outputs: &[10],
                        tanks: &[tank(
                            10_000,
                            Open::Both,
                            &[
                                "minecraft:water",
                                "forestry:fluid_seed_oil",
                                "forestry:fluid_honey",
                            ],
                        )],
                        energy: Some((1100, 4000)),
                    }
                }
            }
            Self::Centrifuge => {
                const {
                    &Spec {
                        name: "centrifuge",
                        slots: 10,
                        inputs: 0..1,
                        more_inputs: &[],
                        outputs: &[1, 2, 3, 4, 5, 6, 7, 8, 9],
                        tanks: &[],
                        energy: Some((800, 5000)),
                    }
                }
            }
            Self::Fermenter => {
                const {
                    &Spec {
                        name: "fermenter",
                        slots: 5,
                        inputs: 0..2,
                        more_inputs: &[3, 4],
                        outputs: &[2],
                        tanks: &[
                            tank(
                                10_000,
                                Open::In,
                                &[
                                    "minecraft:water",
                                    "forestry:fluid_juice",
                                    "forestry:fluid_honey",
                                ],
                            ),
                            tank(10_000, Open::Out, BREWED),
                        ],
                        energy: Some((2000, 8000)),
                    }
                }
            }
            Self::Moistener => {
                const {
                    &Spec {
                        name: "moistener",
                        slots: 12,
                        inputs: 0..9,
                        more_inputs: &[10, 11],
                        outputs: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 10],
                        tanks: &[tank(10_000, Open::Both, WATER)],
                        energy: None,
                    }
                }
            }
            Self::Squeezer => {
                const {
                    &Spec {
                        name: "squeezer",
                        slots: 12,
                        inputs: 0..9,
                        more_inputs: &[10],
                        outputs: &[9, 11],
                        tanks: &[tank(10_000, Open::Out, &[])],
                        energy: Some((1100, 5000)),
                    }
                }
            }
            Self::Still => {
                const {
                    &Spec {
                        name: "still",
                        slots: 3,
                        inputs: 1..3,
                        more_inputs: &[],
                        outputs: &[0],
                        tanks: &[
                            tank(10_000, Open::In, BREWED),
                            tank(
                                10_000,
                                Open::Out,
                                &["forestry:fluid_ethanol", "forestry:fluid_mead"],
                            ),
                        ],
                        energy: Some((1100, 8000)),
                    }
                }
            }
            Self::Raintank => {
                const {
                    &Spec {
                        name: "raintank",
                        slots: 2,
                        inputs: 0..1,
                        more_inputs: &[],
                        outputs: &[1],
                        tanks: &[tank(30_000, Open::Both, WATER)],
                        energy: None,
                    }
                }
            }
            Self::Fabricator => {
                const {
                    &Spec {
                        name: "fabricator",
                        slots: 30,
                        inputs: 0..2,
                        more_inputs: &[
                            12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
                        ],
                        outputs: &[2],
                        tanks: &[tank(8_000, Open::Closed, &["forestry:fluid_glass"])],
                        energy: Some((1100, 3300)),
                    }
                }
            }
            Self::Rainmaker => {
                const {
                    &Spec {
                        name: "rainmaker",
                        slots: 1,
                        inputs: 0..1,
                        more_inputs: &[],
                        outputs: &[],
                        tanks: &[],
                        energy: None,
                    }
                }
            }
        }
    }

    /// The ghost crafting grid's cells: the carpenter and the fabricator have one.
    pub const fn has_grid(self) -> bool {
        matches!(self, Self::Carpenter | Self::Fabricator)
    }

    /// RF the store holds.
    pub const fn capacity(self) -> i32 {
        match self.spec().energy {
            Some((_, capacity)) => scaled(capacity),
            None => 0,
        }
    }

    /// RF one push may bring.
    pub const fn max_in(self) -> i32 {
        match self.spec().energy {
            Some((most, _)) => scaled(most),
            None => 0,
        }
    }
}

/// What a machine asks of the world and of the game's items.
pub trait World {
    /// Whether the item is in the tag (no `#`).
    fn tagged(&self, item: &str, tag: &str) -> bool;
    fn max_stack(&self, item: &str) -> u32;
    /// The filled item an empty container becomes with this fluid, and how many mB it takes.
    fn filled(&self, empty: &str, fluid: &str) -> Option<(String, u32)>;
    /// What a filled container holds and what is left of it (nothing for a can).
    fn contents(&self, filled: &str) -> Option<(FluidStack, Option<String>)>;
    /// The light above the block, 0 to 15.
    fn light_above(&self) -> i32;
    fn powered(&self) -> bool;
    fn raining(&self) -> bool;
    fn sees_sky(&self) -> bool;
    fn rainy_biome(&self) -> bool;
    /// A number that grows by one a tick, with an offset of this block's own.
    fn clock(&self) -> i64;
    /// Rain for so many ticks, or an end to it.
    fn set_rain(&mut self, ticks: Option<i32>);
}

/// Whether an item is what a recipe asks for: `minecraft:dirt`, or `#c:ingots/tin`.
pub fn fits(world: &dyn World, want: &str, item: &str) -> bool {
    match want.strip_prefix('#') {
        Some(tag) => world.tagged(item, tag),
        None => want == item,
    }
}

/// Why a machine does not work, shown in its screen's ledger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stop {
    #[default]
    None,
    Redstone,
    NoPower,
    NoRecipe,
    NoResource,
    NoLiquid,
    NoFuel,
    NoSpace,
    NoTankSpace,
    NotDark,
    NoSky,
    DryBiome,
    NotRaining,
}

/// What is saved of a machine. Its items, tanks and energy are the engine's: they are copied in each tick.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Machine {
    /// Steps of the work cycle done, of `steps`; `cost` is the RF of the whole cycle.
    pub work: i32,
    pub steps: i32,
    pub cost: i32,
    pub no_power: i32,
    pub stop: Stop,
    /// The nine ids of the ghost grid, "" for an empty cell.
    pub grid: Vec<String>,
    /// The recipe the cycle was set up for, so that a new one starts anew.
    pub recipe: String,
    /// Products with no room yet (the centrifuge, the moistener).
    pub pending: Vec<ItemStack>,
    /// The circuit board in the socket; its block keeps it beside this.
    #[serde(skip)]
    pub board: Option<crate::circuits::Board>,
    /// The fermenter: mB still to ferment, of `ferment_total`, from `resource`; the fuel's cycles left.
    pub ferment: i32,
    pub ferment_total: i32,
    pub resource: String,
    pub fuel: i32,
    pub fuel_total: i32,
    pub fuel_value: i32,
    /// The still's unit of input, taken from the tank.
    pub buffered: Option<FluidStack>,
    /// The moistener: ticks to age the working item and to make the product.
    pub burn: i32,
    pub burn_total: i32,
    pub make: i32,
    pub make_total: i32,
    pub making: String,
    /// The fabricator.
    pub heat: i32,
    #[serde(skip)]
    pub melting: i32,
    /// The rain tank: checks until the container in slot 0 is full.
    pub filling: i32,
    /// The rainmaker (`TileMill`).
    pub charge: i32,
    pub stage: i32,
    pub progress: f32,
    pub speed: f32,
    pub duration: i32,
    pub reverse: bool,
    #[serde(skip)]
    pub slots: Slots,
    #[serde(skip)]
    pub tanks: Vec<FluidTank>,
    #[serde(skip)]
    pub energy: i32,
}

/// Puts a stack into the first of the slots with room for all of it; false, and nothing done, when none has.
pub fn put(slots: &mut Slots, into: Range<usize>, stack: &ItemStack, really: bool) -> bool {
    let room = |slot: &Option<ItemStack>| match slot {
        None => true,
        Some(held) => held.can_merge(stack) && held.count + stack.count <= held.max_stack_size,
    };
    let same = into
        .clone()
        .find(|&i| slots[i].is_some() && room(&slots[i]));
    let Some(at) = same.or_else(|| into.clone().find(|&i| slots[i].is_none())) else {
        return false;
    };
    if really {
        match &mut slots[at] {
            Some(held) => held.count += stack.count,
            slot => *slot = Some(stack.clone()),
        }
    }
    true
}

fn take_one(slot: &mut Option<ItemStack>) {
    if let Some(held) = slot {
        held.count -= 1;
        if held.count == 0 {
            *slot = None;
        }
    }
}

/// Takes one item for each want out of the slots; false, and nothing taken, when one is missing.
fn take_set(
    world: &dyn World,
    slots: &mut Slots,
    from: Range<usize>,
    wants: &[&str],
    really: bool,
) -> bool {
    let mut left = slots.clone();
    for want in wants {
        let found = left[from.clone()].iter().position(|slot| {
            slot.as_ref()
                .is_some_and(|held| fits(world, want, &held.item_id))
        });
        let Some(at) = found else { return false };
        take_one(&mut left[from.start + at]);
    }
    if really {
        *slots = left;
    }
    true
}

fn made(world: &dyn World, item: &str, count: u32) -> ItemStack {
    ItemStack::new(item, count).with_max_stack(world.max_stack(item))
}

/// Whether the recipe's rows, anywhere in the 3x3 grid, are what the grid shows.
pub fn shaped(world: &dyn World, rows: &[&str], key: &[(char, &str)], grid: &[String]) -> bool {
    placed(rows).any(|cells| {
        cells.iter().enumerate().all(|(i, want)| {
            let has = grid.get(i).map_or("", String::as_str);
            match want {
                ' ' => has.is_empty(),
                sign => !has.is_empty() && fits(world, wanted(key, *sign), has),
            }
        })
    })
}

fn wanted<'a>(key: &[(char, &'a str)], sign: char) -> &'a str {
    key.iter().find(|(c, _)| *c == sign).map_or("", |(_, w)| w)
}

/// The pattern in every place of a 3x3 grid it fits.
fn placed(rows: &[&str]) -> impl Iterator<Item = [char; 9]> {
    let rows: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
    let (high, wide) = (rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0));
    (0..=3 - high).flat_map(move |down| {
        let rows = rows.clone();
        (0..=3 - wide).map(move |right| {
            let mut cells = [' '; 9];
            for (y, row) in rows.iter().enumerate() {
                for (x, sign) in row.iter().enumerate() {
                    cells[(y + down) * 3 + x + right] = *sign;
                }
            }
            cells
        })
    })
}

/// What one tick changed that the glue shows or plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    /// The rainmaker went off: thunder and smoke.
    pub activated: bool,
}

impl Machine {
    pub fn tick(&mut self, kind: Kind, world: &mut dyn World, rng: &mut XorShift64) -> Done {
        let clock = world.clock();
        let exchange = clock % EXCHANGE == 0;
        let mut done = Done::default();
        match kind {
            Kind::Moistener => {
                if exchange {
                    self.drain_container(world, 10, 0, None);
                }
                self.moisten(world);
            }
            Kind::Raintank => {
                if exchange {
                    self.collect_rain(world);
                }
            }
            Kind::Rainmaker => done.activated = self.mill(world),
            _ => {
                if clock % INTERVAL == 0 {
                    self.powered(kind, world, rng, exchange);
                }
                if exchange {
                    self.exchange(kind, world);
                }
                if kind == Kind::Fabricator {
                    self.melt(world);
                }
            }
        }
        done
    }

    /// `TilePowered.updateServerSide`: a cycle is `steps` steps, 5 ticks each, and each takes its part of the cost.
    fn powered(&mut self, kind: Kind, world: &mut dyn World, rng: &mut XorShift64, look: bool) {
        if world.powered() {
            self.stop = Stop::Redstone;
            return;
        }
        if let Err(stop) = self.has_work(kind, world, look) {
            self.stop = stop;
            // The fabricator heats and spends energy while a recipe is set, whatever is missing.
            if kind != Kind::Fabricator || stop == Stop::NoRecipe {
                return;
            }
        } else if self.stop != Stop::NoPower {
            self.stop = Stop::None;
        }
        let upgrades = self.board.as_ref().map(crate::circuits::Board::upgrades);
        let (speed, power) = upgrades.unwrap_or((1.0, 1.0));
        let steps = (f64::from(self.steps) / speed).round() as i32;
        if self.work < steps {
            let cost = (f64::from(scaled(self.cost)) * power).round() as i32;
            let part = (cost + steps - 1) / steps;
            if self.energy >= part {
                self.energy -= part;
                self.work += 1;
                self.no_power = 0;
                if self.stop == Stop::NoPower {
                    self.stop = Stop::None;
                }
            } else {
                self.no_power += 1;
                if self.no_power > 4 {
                    self.stop = Stop::NoPower;
                }
            }
        }
        if self.work >= steps && self.cycle(kind, world, rng) {
            self.work = 0;
        }
    }

    /// A new recipe starts its cycle anew.
    fn set_up(&mut self, recipe: String, steps: i32, cost: i32) {
        if self.recipe != recipe {
            self.recipe = recipe;
            self.steps = steps.max(1);
            self.cost = cost;
            self.work = 0;
        }
    }

    fn has_work(&mut self, kind: Kind, world: &dyn World, look: bool) -> Result<(), Stop> {
        match kind {
            Kind::Bottler => {
                let (_, mb) = self.fillable(world, 0, 0).ok_or(Stop::NoLiquid)?;
                let fluid = self.tanks[0].fluid_id().unwrap_or_default().to_string();
                let can = self.slots[0]
                    .as_ref()
                    .map_or(String::new(), |s| s.item_id.clone());
                // 5 steps and 1000 RF a bucket, more for a thick fluid.
                let time =
                    mb as f32 / 1000.0 * ((recipes::viscosity(&fluid) / 1000.0 - 1.0) / 20.0 + 1.0);
                self.set_up(
                    format!("{can} {fluid}"),
                    (time * 5.0).round() as i32,
                    (time * 1000.0).round() as i32,
                );
                self.fill_container(world, 0, 0, 1..2, false)
            }
            Kind::Carpenter => {
                // The Java looks its recipe up every 20 ticks; a lost one is noticed there too.
                if look || self.recipe.is_empty() {
                    match self.carpenter(world) {
                        Some(found) => self.set_up(found.id(), found.time, found.time * 204),
                        None => self.recipe.clear(),
                    }
                }
                let found = self.carpenter(world).ok_or(Stop::NoRecipe)?;
                if found.fluid.is_some_and(|(fluid, mb)| {
                    self.tanks[0].fluid_id() != Some(fluid) || self.tanks[0].amount_mb() < mb
                }) {
                    return Err(Stop::NoLiquid);
                }
                let has_box = found.crate_box.is_empty()
                    || self.slots[9]
                        .as_ref()
                        .is_some_and(|s| s.item_id == found.crate_box);
                if !has_box || !take_set(world, &mut self.slots, 12..30, &found.wants(), false) {
                    return Err(Stop::NoResource);
                }
                let product = made(world, &found.product, found.count);
                put(&mut self.slots, 10..11, &product, false)
                    .then_some(())
                    .ok_or(Stop::NoSpace)
            }
            Kind::Centrifuge => {
                let input = self.slots[0].as_ref().map(|s| s.item_id.clone());
                if let Some(found) = input.as_deref().and_then(Centrifuge::find) {
                    self.set_up(found.input.to_string(), found.time, found.time * 160);
                } else if input.is_some() {
                    return Err(Stop::NoRecipe);
                }
                // A product left waits for room, also when there is no more to spin.
                if input.is_none() && self.pending.is_empty() {
                    return Err(Stop::NoResource);
                }
                Ok(())
            }
            Kind::Fermenter => self.can_ferment(world),
            Kind::Squeezer => {
                if self.slots[..9].iter().all(Option::is_none) {
                    return Err(Stop::NoResource);
                }
                let found = Squeeze::find(world, &self.slots).ok_or(Stop::NoRecipe)?;
                self.set_up(found.id.clone(), found.time, found.time * 200);
                let out = &found.fluid;
                if self.tanks[0].fill(out.clone(), false) < out.amount_mb {
                    return Err(Stop::NoTankSpace);
                }
                match &found.remnant {
                    Some((item, count, _)) => {
                        put(&mut self.slots, 9..10, &made(world, item, *count), false)
                            .then_some(())
                            .ok_or(Stop::NoSpace)
                    }
                    None => Ok(()),
                }
            }
            Kind::Still => {
                let held = self.buffered.as_ref().map(|f| f.fluid_id.clone());
                let fluid = held.or_else(|| self.tanks[0].fluid_id().map(String::from));
                let found = fluid
                    .and_then(|id| Still::find(&id))
                    .ok_or(Stop::NoRecipe)?;
                self.set_up(found.input.0.to_string(), found.cycles, found.cycles * 200);
                if self.buffered.is_none() {
                    let unit = found.cycles as u32 * found.input.1;
                    if self.tanks[0].amount_mb() < unit {
                        return Err(Stop::NoLiquid);
                    }
                    self.buffered = self.tanks[0].drain(unit, true);
                }
                let out = FluidStack::new(found.output.0, found.output.1 * found.cycles as u32);
                (self.tanks[1].fill(out.clone(), false) == out.amount_mb)
                    .then_some(())
                    .ok_or(Stop::NoTankSpace)
            }
            Kind::Fabricator => {
                self.steps = 4; // `TilePowered`'s own
                self.cost = 200;
                let found = self.fabrication(world).ok_or(Stop::NoRecipe)?;
                if !take_set(world, &mut self.slots, 12..30, &found.wants(), false) {
                    return Err(Stop::NoResource);
                }
                (self.tanks[0].amount_mb() >= found.glass)
                    .then_some(())
                    .ok_or(Stop::NoLiquid)
            }
            Kind::Moistener | Kind::Raintank | Kind::Rainmaker => Err(Stop::None),
        }
    }

    /// The end of a cycle; false when nothing came of it, and the last step is tried again.
    fn cycle(&mut self, kind: Kind, world: &dyn World, rng: &mut XorShift64) -> bool {
        match kind {
            Kind::Bottler => self.fill_container(world, 0, 0, 1..2, true).is_ok(),
            Kind::Carpenter => {
                let Some(found) = self.carpenter(world) else {
                    return false;
                };
                if !take_set(world, &mut self.slots, 12..30, &found.wants(), true) {
                    return false;
                }
                if let Some((_, mb)) = found.fluid {
                    self.tanks[0].drain(mb, true);
                }
                if !found.crate_box.is_empty() {
                    take_one(&mut self.slots[9]);
                }
                let product = made(world, &found.product, found.count);
                put(&mut self.slots, 10..11, &product, true)
            }
            Kind::Centrifuge => {
                if self.put_pending(1..10) || !self.pending.is_empty() {
                    return false;
                }
                let input = self.slots[0].as_ref().map(|s| s.item_id.clone());
                let Some(found) = input.and_then(|id| Centrifuge::find(&id)) else {
                    return false;
                };
                for (item, count, chance) in found.products {
                    if rng.chance_percent(*chance) {
                        self.pending.push(made(world, item, *count));
                    }
                }
                take_one(&mut self.slots[0]);
                self.put_pending(1..10);
                true
            }
            Kind::Fermenter => self.ferment(),
            Kind::Squeezer => {
                let Some(found) = Squeeze::find(world, &self.slots) else {
                    return false;
                };
                let wants: Vec<&str> = found.inputs.iter().map(String::as_str).collect();
                if !take_set(world, &mut self.slots, 0..9, &wants, true) {
                    return false;
                }
                self.tanks[0].fill(found.fluid, true);
                if let Some((item, count, chance)) = found.remnant
                    && rng.chance_percent(chance)
                {
                    put(&mut self.slots, 9..10, &made(world, &item, count), true);
                }
                true
            }
            Kind::Still => {
                let held = self.buffered.as_ref().map(|f| f.fluid_id.clone());
                let Some(found) = held.and_then(|id| Still::find(&id)) else {
                    return false;
                };
                let mb = found.output.1 * found.cycles as u32;
                self.tanks[1].fill(FluidStack::new(found.output.0, mb), true);
                self.buffered = None;
                true
            }
            Kind::Fabricator => {
                self.heat = (self.heat + 100).min(MAX_HEAT);
                self.fabricate(world);
                true
            }
            Kind::Moistener | Kind::Raintank | Kind::Rainmaker => false,
        }
    }

    /// The containers of the powered machines, every 20 ticks.
    fn exchange(&mut self, kind: Kind, world: &dyn World) {
        let filter = |tank: usize| kind.spec().tanks[tank].filter;
        match kind {
            Kind::Bottler => self.drain_container(world, 2, 0, None),
            Kind::Carpenter => self.drain_container(world, 11, 0, Some(filter(0))),
            Kind::Fermenter => {
                self.drain_container(world, 4, 0, Some(filter(0)));
                let _ = self.fill_container(world, 3, 1, 2..3, true);
            }
            Kind::Squeezer => {
                let _ = self.fill_container(world, 10, 0, 11..12, true);
            }
            Kind::Still => {
                self.drain_container(world, 2, 0, Some(filter(0)));
                let _ = self.fill_container(world, 1, 1, 0..1, true);
            }
            _ => {}
        }
    }

    /// `FluidHelper.drainContainers`: empties a full container into the tank, if all of it fits.
    fn drain_container(
        &mut self,
        world: &dyn World,
        slot: usize,
        tank: usize,
        filter: Option<&[&str]>,
    ) {
        let Some(held) = &self.slots[slot] else {
            return;
        };
        let Some((fluid, rest)) = world.contents(&held.item_id) else {
            return;
        };
        if filter.is_some_and(|filter| !filter.contains(&fluid.fluid_id.as_str()))
            // An empty bucket needs the slot to itself.
            || (rest.is_some() && held.count > 1)
            || self.tanks[tank].fill(fluid.clone(), false) < fluid.amount_mb
        {
            return;
        }
        self.tanks[tank].fill(fluid, true);
        take_one(&mut self.slots[slot]);
        if let Some(rest) = rest {
            self.slots[slot] = Some(made(world, &rest, 1));
        }
    }

    /// What the container in the slot becomes with the tank's fluid.
    fn fillable(&self, world: &dyn World, slot: usize, tank: usize) -> Option<(String, u32)> {
        let empty = self.slots[slot].as_ref()?;
        world.filled(&empty.item_id, self.tanks[tank].fluid_id()?)
    }

    /// `FluidHelper.fillContainers`: fills one container and moves it on.
    fn fill_container(
        &mut self,
        world: &dyn World,
        slot: usize,
        tank: usize,
        to: Range<usize>,
        really: bool,
    ) -> Result<(), Stop> {
        let (full, mb) = self.fillable(world, slot, tank).ok_or(Stop::NoLiquid)?;
        if self.tanks[tank].amount_mb() < mb {
            return Err(Stop::NoLiquid);
        }
        if !put(&mut self.slots, to, &made(world, &full, 1), really) {
            return Err(Stop::NoSpace);
        }
        if really {
            self.tanks[tank].drain(mb, true);
            take_one(&mut self.slots[slot]);
        }
        Ok(())
    }

    /// Puts the first waiting product away; true when it did.
    fn put_pending(&mut self, into: Range<usize>) -> bool {
        let Some(last) = self.pending.last().cloned() else {
            return false;
        };
        let placed = put(&mut self.slots, into, &last, true);
        if placed {
            self.pending.pop();
        } else {
            self.stop = Stop::NoSpace;
        }
        placed
    }

    /// The carpenter's recipe for its grid, box and fluid.
    pub fn carpenter(&self, world: &dyn World) -> Option<Carpenter> {
        let boxed = self.slots.get(9)?.as_ref().map_or("", |s| &s.item_id);
        Carpenter::find(world, &self.grid, boxed, self.tanks[0].fluid_id())
    }

    pub fn fabrication(&self, world: &dyn World) -> Option<recipes::Fabrication> {
        let plan = self.slots.get(1)?.as_ref().map_or("", |s| &s.item_id);
        recipes::Fabrication::find(world, &self.grid, plan)
    }

    /// `TileFermenter.hasWork`.
    fn can_ferment(&mut self, world: &dyn World) -> Result<(), Stop> {
        self.steps = 4;
        self.cost = 4200;
        let fluid = self.tanks[0].fluid_id().map(String::from);
        if self.ferment <= 0
            && let (Some(held), Some(_)) = (&self.slots[0], &fluid)
            && let Some(mb) = recipes::fermentable(world, &held.item_id)
            // Honeydew brews in honey only.
            && (held.item_id != MEAD_FROM || fluid.as_deref() == Some("forestry:fluid_honey"))
        {
            self.resource = held.item_id.clone();
            self.ferment = mb;
            self.ferment_total = mb;
            take_one(&mut self.slots[0]);
        }
        if self.fuel <= 0
            && let Some(held) = &self.slots[1]
            && let Some((value, cycles)) = recipes::fermenter_fuel(&held.item_id)
        {
            (self.fuel, self.fuel_total, self.fuel_value) = (cycles, cycles, value);
            take_one(&mut self.slots[1]);
        }
        if self.ferment <= 0 {
            return Err(match (&self.slots[0], &fluid) {
                (None, _) => Stop::NoResource,
                (_, None) => Stop::NoLiquid,
                _ => Stop::NoRecipe,
            });
        }
        if self.fuel <= 0 {
            return Err(Stop::NoFuel);
        }
        if (self.tanks[0].amount_mb() as i32) < self.fuel_value {
            return Err(Stop::NoLiquid);
        }
        let out = self.fermented();
        (self.tanks[1].fill(out.clone(), false) == out.amount_mb)
            .then_some(())
            .ok_or(Stop::NoTankSpace)
    }

    /// The biomass of one cycle: half as much again from juice or honey.
    fn fermented(&self) -> FluidStack {
        if self.resource == MEAD_FROM {
            let mb = self.ferment.min(self.fuel_value) as u32;
            return FluidStack::new("forestry:fluid_short_mead", mb);
        }
        let better = self.tanks[0]
            .fluid_id()
            .is_some_and(|id| id != "minecraft:water");
        let mb = self.ferment.min(self.fuel_value) as f32 * if better { 1.5 } else { 1.0 };
        FluidStack::new("forestry:fluid_biomass", mb.round() as u32)
    }

    fn ferment(&mut self) -> bool {
        let out = self.fermented();
        self.tanks[1].fill(out, true);
        self.tanks[0].drain(self.fuel_value as u32, true);
        self.fuel -= 1;
        self.ferment -= self.fuel_value;
        true
    }

    /// `TileFabricator.updateServerSide` after its power: metal melts, glass sets, heat is lost.
    fn melt(&mut self, world: &dyn World) {
        let smelting = |slot: &Option<ItemStack>| {
            slot.as_ref()
                .and_then(|s| recipes::smelting(world, &s.item_id))
        };
        if let Some((mb, point)) = smelting(&self.slots[0])
            && point <= self.heat
        {
            let glass = FluidStack::new("forestry:fluid_glass", mb);
            if self.tanks[0].fill(glass.clone(), false) == mb {
                take_one(&mut self.slots[0]);
                self.tanks[0].fill(glass, true);
                self.melting = point;
            }
        }
        if self.tanks[0].amount_mb() > 0 && self.heat < self.melting_point(world) - 100 {
            self.tanks[0].drain(5, true);
        }
        self.heat -= match self.heat {
            2501.. => 2,
            1.. => 1,
            _ => 0,
        };
    }

    /// `TileFabricator.getMeltingPoint`.
    pub fn melting_point(&self, world: &dyn World) -> i32 {
        match &self.slots[0] {
            Some(held) => recipes::smelting(world, &held.item_id).map_or(0, |(_, point)| point),
            None if self.tanks[0].amount_mb() > 0 => self.melting,
            None => 0,
        }
    }

    fn fabricate(&mut self, world: &dyn World) {
        let Some(found) = self.fabrication(world) else {
            return;
        };
        if self.slots[2].is_some()
            || self.tanks[0].amount_mb() < found.glass
            || !take_set(world, &mut self.slots, 12..30, &found.wants(), true)
        {
            return;
        }
        self.tanks[0].drain(found.glass, true);
        self.slots[2] = Some(made(world, &found.product, found.count));
    }

    /// `TileMoistener.updateServerSide`.
    fn moisten(&mut self, world: &dyn World) {
        let light = world.light_above();
        if light > 11 {
            self.stop = Stop::NotDark;
            return;
        }
        self.stop = Stop::None;
        let speed = match light {
            9.. => 1,
            7.. => 2,
            5.. => 3,
            _ => 4,
        };
        if self.burn > 0 && self.pending.is_empty() {
            if self.tanks[0].amount_mb() == 0 {
                self.stop = Stop::NoLiquid;
                return;
            }
            if !self.moistener_recipe() {
                return;
            }
            self.tanks[0].drain(1, true);
            self.burn -= speed;
            self.make -= speed;
            if self.make <= 0 {
                self.pending.push(made(world, &self.making, 1));
                take_one(&mut self.slots[11]);
                self.recipe.clear();
                self.moistener_recipe();
                self.put_pending(0..6);
            }
        } else if !self.pending.is_empty() {
            self.put_pending(0..6);
        } else if self.rotate_working(world) {
            self.moistener_recipe();
            let held = self.slots[9]
                .as_ref()
                .and_then(|s| recipes::aging(&s.item_id));
            if let Some(aging) = held {
                self.burn = aging.time;
                self.burn_total = aging.time;
            }
        } else {
            self.rotate_reservoir();
        }
    }

    /// Whether slot 11 holds something to moisten; a new thing starts its time anew.
    fn moistener_recipe(&mut self) -> bool {
        let held = self.slots[11]
            .as_ref()
            .map_or(String::new(), |s| s.item_id.clone());
        let Some((product, time)) = recipes::moistened(&held) else {
            self.recipe.clear();
            self.make = 0;
            self.make_total = 0;
            self.stop = Stop::NoRecipe;
            return false;
        };
        if self.recipe != held {
            self.recipe = held;
            self.making = product.to_string();
            self.make = time;
            self.make_total = time;
        }
        true
    }

    /// The aged item goes back to the reservoir as what it became, and the youngest one there is next.
    fn rotate_working(&mut self, world: &dyn World) -> bool {
        if let Some(held) = self.slots[9].clone() {
            let aged = recipes::aging(&held.item_id).map_or(held.item_id.as_str(), |a| a.product);
            if !put(&mut self.slots, 6..9, &made(world, aged, 1), true) {
                self.stop = Stop::NoSpace;
                return false;
            }
            take_one(&mut self.slots[9]);
            if self.slots[9].is_some() {
                return true;
            }
        }
        let Some(next) = self.youngest(6..9) else {
            self.stop = Stop::NoResource;
            return false;
        };
        let mut one = self.slots[next]
            .clone()
            .expect("the youngest is in its slot");
        one.count = 1;
        take_one(&mut self.slots[next]);
        self.slots[9] = Some(one);
        true
    }

    /// The slot with the item that has aged least.
    fn youngest(&self, among: Range<usize>) -> Option<usize> {
        let stage = |i: usize| {
            self.slots[i]
                .as_ref()
                .and_then(|s| recipes::aging(&s.item_id))
                .map(|a| (a.stage, i))
        };
        among.filter_map(stage).min().map(|(_, i)| i)
    }

    /// Finished items go to the stash; young ones come from it.
    fn rotate_reservoir(&mut self) {
        let mut shifted = 0;
        for slot in 6..9 {
            let finished = self.slots[slot]
                .as_ref()
                .is_some_and(|s| recipes::aging(&s.item_id).is_none());
            if finished && let Some(free) = (0..6).find(|&i| self.slots[i].is_none()) {
                self.slots[free] = self.slots[slot].take();
                shifted += 1;
            }
        }
        for _ in 0..if shifted == 0 { 2 } else { shifted } {
            let Some(from) = self.youngest(0..6) else {
                return;
            };
            let stack = self.slots[from]
                .clone()
                .expect("the youngest is in its slot");
            if put(&mut self.slots, 6..9, &stack, true) {
                self.slots[from] = None;
            }
        }
    }

    /// `TileRaintank.updateServerSide`, every 20 ticks.
    fn collect_rain(&mut self, world: &dyn World) {
        self.stop = if !world.rainy_biome() {
            Stop::DryBiome
        } else if !world.sees_sky() {
            Stop::NoSky
        } else if !world.raining() {
            Stop::NotRaining
        } else {
            self.tanks[0].fill(FluidStack::new("minecraft:water", 10), true);
            Stop::None
        };
        let empty = self.slots[0]
            .as_ref()
            .map_or(String::new(), |s| s.item_id.clone());
        if self.recipe != empty {
            self.recipe = empty;
            self.filling = 0;
        }
        if self.filling == 0 {
            if self.fill_container(world, 0, 0, 1..2, false).is_ok() {
                self.filling = 12;
            }
        } else {
            self.filling -= 1;
            if self.filling == 0 {
                let _ = self.fill_container(world, 0, 0, 1..2, true);
            }
        }
    }

    /// Whether the rainmaker takes this substrate now (`InventoryRainmaker`): only one that changes the weather.
    pub fn takes_substrate(&self, item: &str, raining: bool) -> bool {
        self.idle_mill() && recipes::substrate(item).is_some_and(|s| s.reverse == raining)
    }

    fn idle_mill(&self) -> bool {
        self.charge == 0 && self.progress == 0.0
    }

    /// `TileMillRainmaker.addCharge`; false when the item is no substrate or one is at work.
    pub fn add_charge(&mut self, item: &str) -> bool {
        let Some(found) = recipes::substrate(item).filter(|_| self.charge == 0) else {
            return false;
        };
        self.charge = 1;
        self.speed = found.speed;
        self.duration = found.duration;
        self.reverse = found.reverse;
        true
    }

    /// `TileMill.update`: two half turns a cycle, one charge each; the seventh goes off.
    fn mill(&mut self, world: &mut dyn World) -> bool {
        let item = self.slots[0].as_ref().map(|s| s.item_id.clone());
        if item.is_some_and(|id| self.idle_mill() && self.add_charge(&id)) {
            take_one(&mut self.slots[0]);
        }
        if self.speed == 0.0 {
            self.speed = 0.01;
        }
        if self.charge <= 0 {
            if self.stage > 0 {
                self.progress += self.speed;
            }
            if self.progress > 0.5 {
                self.stage = 2;
            }
            if self.progress > 1.0 {
                self.progress = 0.0;
                self.stage = 0;
            }
            return false;
        }
        self.progress += self.speed;
        if self.stage <= 0 {
            self.stage = 1;
        }
        if self.progress > 0.5 && self.stage == 1 {
            self.stage = 2;
            self.charge = (self.charge + 1).min(7);
        }
        if self.progress <= 1.0 {
            return false;
        }
        self.progress = 0.0;
        self.stage = 0;
        if self.charge < 7 {
            return false;
        }
        world.set_rain((!self.reverse).then_some(self.duration));
        self.charge = 0;
        self.duration = 0;
        self.reverse = false;
        true
    }

    /// `getProgressScaled`.
    pub fn progress(&self, pixels: i32) -> i32 {
        part(self.work, self.steps, pixels)
    }
}

/// `value` of `whole`, in pixels.
pub fn part(value: i32, whole: i32, pixels: i32) -> i32 {
    if whole == 0 {
        0
    } else {
        value * pixels / whole
    }
}

/// Whether a player or a pipe may put the item in the slot (`canSlotAccept`).
pub fn accepts(
    kind: Kind,
    machine: &Machine,
    world: &dyn World,
    slot: usize,
    item: &str,
    raining: bool,
) -> bool {
    let empty = || recipes::EMPTY.contains(&item);
    let full_of = |tank: usize| {
        let filter = kind.spec().tanks[tank].filter;
        world
            .contents(item)
            .is_some_and(|(f, _)| filter.is_empty() || filter.contains(&f.fluid_id.as_str()))
    };
    match (kind, slot) {
        (Kind::Bottler, 0) => empty(),
        (Kind::Bottler, 2) => full_of(0),
        (Kind::Carpenter, 9) => recipes::is_box(item),
        (Kind::Carpenter, 11) => full_of(0),
        (Kind::Carpenter, 12..) => !recipes::is_box(item) && !full_of(0),
        (Kind::Centrifuge, 0) => Centrifuge::find(item).is_some(),
        (Kind::Fermenter, 0) => recipes::fermentable(world, item).is_some(),
        (Kind::Fermenter, 1) => recipes::fermenter_fuel(item).is_some(),
        (Kind::Fermenter, 3) | (Kind::Squeezer, 10) | (Kind::Still, 1) => empty(),
        (Kind::Fermenter, 4) | (Kind::Moistener, 10) | (Kind::Still, 2) => full_of(0),
        (Kind::Moistener, 0..=8) => recipes::aging(item).is_some(),
        (Kind::Moistener, 11) => recipes::moistened(item).is_some(),
        (Kind::Squeezer, 0..=8) => !empty() && Squeeze::uses(world, item),
        (Kind::Raintank, 0) => world.filled(item, "minecraft:water").is_some(),
        (Kind::Fabricator, 0) => recipes::smelting(world, item).is_some(),
        (Kind::Fabricator, 1) => recipes::is_plan(item),
        (Kind::Fabricator, 12..) => {
            !recipes::is_plan(item) && recipes::smelting(world, item).is_none()
        }
        (Kind::Rainmaker, 0) => machine.takes_substrate(item, raining),
        _ => false,
    }
}

/// Whether a pipe may take the item out of the slot (`canExtractItem`).
pub fn gives(kind: Kind, slot: usize, item: &str) -> bool {
    kind.spec().outputs.contains(&slot)
        && !(kind == Kind::Moistener && slot < 9 && recipes::aging(item).is_some())
}
