//! RustyRails's factory machines without the engine: the coke oven, blast furnace, rock crusher, rolling
//! machine, steam oven and steam turbine. Each `tick` moves items and energy by the rules and tells the
//! engine what else to do through `Out`.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

/// A stack of one item in a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pile {
    pub id: String,
    pub count: u32,
    /// The size this item stacks to.
    pub most: u32,
    /// Opaque text that must be equal for two piles to merge.
    pub extra: Option<String>,
}

pub type Slot = Option<Pile>;

/// What the rules ask of the game.
pub trait World {
    /// Whether item `id` is in tag `tag` (given without the `#`).
    fn tagged(&self, id: &str, tag: &str) -> bool;
    /// The vanilla furnace result of one of `pile`.
    fn smelted(&self, pile: &Pile) -> Option<Pile>;
    fn burn_time(&self, id: &str) -> u32;
    fn stack_size(&self, id: &str) -> u32;
    /// A roll in 0.0..1.0.
    fn chance(&mut self) -> f32;
}

/// What the engine must do after a tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    /// Items to throw out into the world.
    pub eject: Vec<Pile>,
    /// A sound to play at the machine.
    pub sound: Option<&'static str>,
    /// Whether the lit state changed this tick.
    pub lit_changed: bool,
    /// The turbine's rotor takes one point of damage.
    pub rotor_damage: bool,
}

#[derive(Deserialize)]
struct Recipes {
    rolling: Vec<Rolling>,
    coke: Vec<Coke>,
    blast: Vec<Blast>,
    crusher: Vec<Crush>,
    blast_fuel: Vec<Fuel>,
}

/// A shaped rolling recipe. `rows` are the pattern (spaces are empty cells), `keys` map a character to an
/// ingredient id or `#tag`.
#[derive(Debug, Deserialize)]
pub struct Rolling {
    pub rows: Vec<String>,
    pub keys: HashMap<String, String>,
    pub out: String,
    pub count: u32,
}

#[derive(Debug, Deserialize)]
pub struct Coke {
    #[serde(rename = "in")]
    pub input: String,
    pub out: String,
    pub count: u32,
    pub creosote: u32,
    pub ticks: u32,
}

#[derive(Debug, Deserialize)]
pub struct Blast {
    #[serde(rename = "in")]
    pub input: String,
    pub out: String,
    pub count: u32,
    pub ticks: u32,
}

/// One rolled output of a crush: it is made when `world.chance()` is below `chance`.
#[derive(Debug, Deserialize)]
pub struct Yield {
    pub item: String,
    pub count: u32,
    pub chance: f32,
}

#[derive(Debug, Deserialize)]
pub struct Crush {
    #[serde(rename = "in")]
    pub input: String,
    pub out: Vec<Yield>,
    /// Slab variants of the old data; skipped when loading.
    #[serde(default)]
    pub meta: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct Fuel {
    #[serde(rename = "in")]
    input: String,
    ticks: u32,
}

static RECIPES: LazyLock<Recipes> = LazyLock::new(|| {
    let mut recipes: Recipes = serde_json::from_str(include_str!("machine_recipes.json"))
        .expect("machine_recipes.json matches the recipe structs");
    recipes.crusher.retain(|c| c.meta.is_none());
    recipes
});

/// Whether `ingredient` (an id, or `#tag`) takes item `id`.
fn ingredient_matches(ingredient: &str, id: &str, world: &dyn World) -> bool {
    match ingredient.strip_prefix('#') {
        Some(tag) => world.tagged(id, tag),
        None => ingredient == id,
    }
}

pub fn coke_recipe(pile: &Pile, world: &dyn World) -> Option<&'static Coke> {
    RECIPES
        .coke
        .iter()
        .find(|r| ingredient_matches(&r.input, &pile.id, world))
}

pub fn blast_recipe(pile: &Pile, world: &dyn World) -> Option<&'static Blast> {
    RECIPES
        .blast
        .iter()
        .find(|r| ingredient_matches(&r.input, &pile.id, world))
}

pub fn crusher_recipe(pile: &Pile, world: &dyn World) -> Option<&'static Crush> {
    RECIPES
        .crusher
        .iter()
        .find(|r| ingredient_matches(&r.input, &pile.id, world))
}

/// Burn ticks of a blast furnace fuel, or None when the item is not fuel.
fn fuel_ticks(pile: &Pile, world: &dyn World) -> Option<u32> {
    RECIPES
        .blast_fuel
        .iter()
        .find(|f| ingredient_matches(&f.input, &pile.id, world))
        .map(|f| f.ticks)
}

/// The rolling recipe for a 3x3 grid (row-major). A pattern may sit anywhere in the grid, and mirrored.
pub fn rolling_recipe(grid: &[Slot], world: &dyn World) -> Option<&'static Rolling> {
    if grid.len() != 9 {
        return None;
    }
    RECIPES.rolling.iter().find(|r| {
        [false, true]
            .iter()
            .any(|&m| shaped_fits(r, grid, m, world))
    })
}

fn shaped_fits(r: &Rolling, grid: &[Slot], mirror: bool, world: &dyn World) -> bool {
    let width = r
        .rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let pattern: Vec<Vec<char>> = r
        .rows
        .iter()
        .map(|row| {
            let mut cells: Vec<char> = row.chars().collect();
            cells.resize(width, ' ');
            if mirror {
                cells.reverse();
            }
            cells
        })
        .collect();
    let (ph, pw) = (pattern.len(), width);
    if ph == 0 || pw == 0 || ph > 3 || pw > 3 {
        return false;
    }
    (0..=3 - ph).any(|oy| {
        (0..=3 - pw).any(|ox| {
            (0..9).all(|i| {
                let (gy, gx) = (i / 3, i % 3);
                let inside = (oy..oy + ph).contains(&gy) && (ox..ox + pw).contains(&gx);
                let want = if inside {
                    pattern[gy - oy][gx - ox]
                } else {
                    ' '
                };
                match (want, &grid[i]) {
                    (' ', slot) => slot.is_none(),
                    (c, Some(p)) => r
                        .keys
                        .get(&c.to_string())
                        .is_some_and(|ing| ingredient_matches(ing, &p.id, world)),
                    (_, None) => false,
                }
            })
        })
    })
}

/// A new pile of `count` of `id`, sized by the world.
fn make(world: &dyn World, id: &str, count: u32) -> Pile {
    Pile {
        id: id.to_string(),
        count,
        most: world.stack_size(id),
        extra: None,
    }
}

/// Room check: `add` fits in `slot` when the slot is empty, or holds the same item with room left.
pub(crate) fn fits(slot: &Slot, add: &Pile) -> bool {
    match slot {
        None => add.count <= add.most,
        Some(p) => p.id == add.id && p.extra == add.extra && p.count + add.count <= p.most,
    }
}

/// Adds `add` to `slot`. Call `fits` first.
pub(crate) fn put(slot: &mut Slot, add: &Pile) {
    match slot {
        None => *slot = Some(add.clone()),
        Some(p) => p.count += add.count,
    }
}

/// Adds `add` to a slot holding the same item with room first, then to an empty one, so a pile is not
/// split over an empty slot. False when none fits, and nothing changes.
pub(crate) fn put_any(slots: &mut [Slot], add: &Pile) -> bool {
    let merge = slots.iter().position(|s| s.is_some() && fits(s, add));
    let target = merge.or_else(|| slots.iter().position(|s| s.is_none() && fits(s, add)));
    match target {
        Some(i) => {
            put(&mut slots[i], add);
            true
        }
        None => false,
    }
}

/// Takes `n` items out of `slot`, emptying it at zero.
pub(crate) fn shrink(slot: &mut Slot, n: u32) {
    if let Some(p) = slot {
        p.count = p.count.saturating_sub(n);
        if p.count == 0 {
            *slot = None;
        }
    }
}

/// `done / total` of a bar `size` long, clamped; 0 when either is 0.
fn bar(done: u32, total: u32, size: u32) -> u32 {
    if done == 0 || total == 0 {
        0
    } else {
        (done.saturating_mul(size) / total).min(size)
    }
}

/// Coke oven: 4 slots (0 input, 1 output). Steps every 50 ticks.
pub const COKE_INPUT: usize = 0;
pub const COKE_OUTPUT: usize = 1;
pub const COKE_STEP: u32 = 50;
/// Time shown before a recipe is known.
pub const COKE_TIME: u32 = 3600;
pub const COKE_CREOSOTE_CAP: f32 = 64000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CokeOven {
    pub cook: u32,
    pub cooking: bool,
    pub total: u32,
}

impl Default for CokeOven {
    fn default() -> Self {
        Self {
            cook: 0,
            cooking: false,
            total: COKE_TIME,
        }
    }
}

impl CokeOven {
    pub fn scaled(&self, size: u32) -> u32 {
        bar(self.cook, self.total, size)
    }

    pub fn tick(
        &mut self,
        clock: i64,
        slots: &mut [Slot],
        creosote: &mut f32,
        world: &mut dyn World,
    ) -> Out {
        let before = self.cooking;
        let mut out = Out::default();
        if clock % i64::from(COKE_STEP) == 0 {
            match slots[COKE_INPUT]
                .as_ref()
                .and_then(|p| coke_recipe(p, &*world))
            {
                None => {
                    self.cooking = false;
                    self.cook = 0;
                    self.total = COKE_TIME;
                    out.eject.extend(slots[COKE_INPUT].take());
                }
                Some(r) => {
                    self.total = r.ticks;
                    let product = make(&*world, &r.out, r.count);
                    self.cooking = fits(&slots[COKE_OUTPUT], &product)
                        && *creosote + r.creosote as f32 <= COKE_CREOSOTE_CAP;
                    if self.cooking {
                        self.cook += COKE_STEP;
                        if self.cook >= r.ticks {
                            put(&mut slots[COKE_OUTPUT], &product);
                            *creosote += r.creosote as f32;
                            shrink(&mut slots[COKE_INPUT], 1);
                            self.cook = 0;
                        }
                    }
                }
            }
        }
        out.lit_changed = before != self.cooking;
        out
    }
}

/// Blast furnace: 3 slots (0 input, 1 fuel, 2 output). Cooks every 8 ticks while burning; the burn
/// drops 5 a tick.
pub const BLAST_INPUT: usize = 0;
pub const BLAST_FUEL: usize = 1;
pub const BLAST_OUTPUT: usize = 2;
pub const BLAST_STEP: u32 = 8;
pub const BLAST_BURN_PER_TICK: u32 = 5;
/// Fuel is taken when the burn is at or below this.
pub const BLAST_FUEL_LOW: u32 = 10;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlastFurnace {
    pub cook: u32,
    /// Burn left, in ticks.
    pub burn: u32,
    /// The burn of the fuel being burnt, for the flame bar.
    pub burn_total: u32,
    /// Cook time of the current recipe, or 1 with none.
    pub total: u32,
}

impl BlastFurnace {
    pub fn scaled(&self, size: u32) -> u32 {
        bar(self.cook, self.total, size)
    }

    /// The flame's height.
    pub fn flame(&self, size: u32) -> u32 {
        bar(self.burn, self.burn_total, size)
    }

    pub fn tick(&mut self, clock: i64, slots: &mut [Slot], world: &mut dyn World) -> Out {
        let before = self.burn > 0;
        let recipe = slots[BLAST_INPUT]
            .as_ref()
            .and_then(|p| blast_recipe(p, &*world));
        self.total = recipe.map_or(1, |r| r.ticks);
        let product = recipe.map(|r| make(&*world, &r.out, r.count));
        let room = product
            .as_ref()
            .is_some_and(|p| fits(&slots[BLAST_OUTPUT], p));

        if self.burn <= BLAST_FUEL_LOW && room {
            if let Some(ticks) = slots[BLAST_FUEL]
                .as_ref()
                .and_then(|p| fuel_ticks(p, &*world))
            {
                shrink(&mut slots[BLAST_FUEL], 1);
                self.burn_total = ticks + self.burn;
                self.burn = self.burn_total;
            }
        }

        if let (Some(r), Some(p), true) = (recipe, product.as_ref(), room) {
            if self.burn > 0 && clock % i64::from(BLAST_STEP) == 0 {
                self.cook += BLAST_STEP;
                if self.cook >= r.ticks {
                    put(&mut slots[BLAST_OUTPUT], p);
                    shrink(&mut slots[BLAST_INPUT], 1);
                    self.cook = 0;
                }
            }
        }

        self.burn = self.burn.saturating_sub(BLAST_BURN_PER_TICK);
        Out {
            lit_changed: before != (self.burn > 0),
            ..Out::default()
        }
    }
}

/// Rock crusher: 18 slots, 0-8 input and 9-17 output. Crushes one item per 100 powered ticks.
pub const CRUSH_INPUTS: usize = 9;
pub const CRUSH_TIME: u32 = 100;
/// Energy per powered tick.
pub const CRUSH_ENERGY: f32 = 16.0;
pub const CRUSH_SOUND: &str = "mob.irongolem.death";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RockCrusher {
    pub progress: u32,
}

impl RockCrusher {
    pub fn scaled(&self, size: u32) -> u32 {
        bar(self.progress, CRUSH_TIME, size)
    }

    /// `slots` is the 18 slots of the crusher.
    pub fn tick(&mut self, slots: &mut [Slot], energy: &mut f32, world: &mut dyn World) -> Out {
        let mut out = Out::default();
        let found = slots
            .iter()
            .take(CRUSH_INPUTS)
            .enumerate()
            .find_map(|(i, s)| {
                let p = s.as_ref()?;
                crusher_recipe(p, &*world).map(|r| (i, r))
            });
        let Some((i, recipe)) = found else {
            self.progress = 0;
            return out;
        };
        if self.progress < CRUSH_TIME {
            if *energy < CRUSH_ENERGY {
                return out;
            }
            *energy -= CRUSH_ENERGY;
            self.progress += 1;
            if self.progress < CRUSH_TIME {
                return out;
            }
        }

        // Roll and place on a copy first, so the input is only used up when every output fits.
        let mut trial: Vec<Slot> = slots[9..18].to_vec();
        for y in &recipe.out {
            if world.chance() < y.chance {
                let pile = make(&*world, &y.item, y.count);
                if !put_any(&mut trial, &pile) {
                    return out;
                }
            }
        }
        slots[9..18].clone_from_slice(&trial);
        shrink(&mut slots[i], 1);
        self.progress = 0;
        out.sound = Some(CRUSH_SOUND);
        out
    }
}

/// Rolling machine: result slot 0, buffer slots 1-4, and a separate 3x3 grid. Crafts in 100 ticks at
/// 5 energy a tick.
pub const ROLL_TIME: u32 = 100;
pub const ROLL_ENERGY: f32 = 5.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RollingMachine {
    pub progress: u32,
}

impl RollingMachine {
    pub fn scaled(&self, size: u32) -> u32 {
        bar(self.progress, ROLL_TIME, size)
    }

    /// `grid` is the 3x3 grid, `slots` the result (0) and the buffer (1-4).
    pub fn tick(
        &mut self,
        grid: &mut [Slot],
        slots: &mut [Slot],
        energy: &mut f32,
        world: &mut dyn World,
    ) -> Out {
        let mut out = Out::default();
        // Buffer items go to the grid slot of the same item with the smallest count; with none, they are
        // thrown out.
        for buffer in slots.iter_mut().take(5).skip(1) {
            while let Some(b) = buffer.clone() {
                let target = grid
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| {
                        s.as_ref()
                            .is_some_and(|p| p.id == b.id && p.extra == b.extra && p.count < p.most)
                    })
                    .min_by_key(|(_, s)| s.as_ref().map_or(0, |p| p.count))
                    .map(|(g, _)| g);
                match target {
                    Some(g) => {
                        put(&mut grid[g], &Pile { count: 1, ..b });
                        shrink(buffer, 1);
                    }
                    None => out.eject.extend(buffer.take()),
                }
            }
        }

        match rolling_recipe(grid, &*world) {
            None => self.progress = 0,
            Some(recipe) => {
                let product = make(&*world, &recipe.out, recipe.count);
                if self.progress >= ROLL_TIME && fits(&slots[0], &product) {
                    for g in grid.iter_mut() {
                        shrink(g, 1);
                    }
                    put(&mut slots[0], &product);
                    self.progress = 0;
                } else if *energy >= ROLL_ENERGY {
                    *energy -= ROLL_ENERGY;
                    self.progress += 1;
                }
            }
        }
        out
    }
}

/// Steam oven: 18 slots, 0-8 input and 9-17 output. A batch takes 256 steps' worth of 16 ticks and 8000
/// mB of steam, and smelts up to 9 items.
pub const STEAM_INPUTS: usize = 9;
pub const STEAM_STEP: u32 = 16;
pub const STEAM_BATCH: u32 = 256;
pub const STEAM_USE: f32 = 8000.0;
pub const STEAM_ITEMS: usize = 9;
pub const STEAM_SOUND: &str = "machine.steamburst";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SteamOven {
    pub cook: u32,
}

impl SteamOven {
    pub fn scaled(&self, size: u32) -> u32 {
        bar(self.cook, STEAM_BATCH, size)
    }

    /// `slots` is the 18 slots of the oven.
    pub fn tick(
        &mut self,
        clock: i64,
        slots: &mut [Slot],
        steam: &mut f32,
        world: &mut dyn World,
    ) -> Out {
        let mut out = Out::default();
        if clock % i64::from(STEAM_STEP) != 0 {
            return out;
        }
        // `hasRecipe`: any input smelts, room or not.
        let has_recipe = slots
            .iter()
            .take(STEAM_INPUTS)
            .flatten()
            .any(|p| world.smelted(&one(p)).is_some());
        if self.cook == 0 {
            if has_recipe && *steam >= STEAM_USE {
                *steam -= STEAM_USE;
                self.cook = 1;
            }
        } else if has_recipe {
            self.cook += STEAM_STEP;
            if self.cook >= STEAM_BATCH && smelt_batch(slots, &*world) {
                self.cook = 0;
                out.sound = Some(STEAM_SOUND);
            }
        } else {
            self.cook = 0;
        }
        out
    }
}

fn one(p: &Pile) -> Pile {
    Pile {
        count: 1,
        ..p.clone()
    }
}

/// `TileSteamOven#smeltItems`: passes over the 9 input slots, one item from each that smelts into a fitting
/// output, until 9 items are smelted. A pass finishes even past 9. True when anything smelted.
fn smelt_batch(slots: &mut [Slot], world: &dyn World) -> bool {
    let (inputs, outputs) = slots.split_at_mut(STEAM_INPUTS);
    let mut count = 0;
    let mut smelted = false;
    let mut changed = true;
    while count < STEAM_ITEMS && changed {
        changed = false;
        for input in inputs.iter_mut() {
            let Some(p) = input.as_ref() else {
                continue;
            };
            let Some(result) = world.smelted(&one(p)) else {
                continue;
            };
            if put_any(outputs, &result) {
                shrink(input, 1);
                count += 1;
                changed = true;
            }
        }
        smelted |= changed;
    }
    smelted
}

/// Steam turbine: rotor in slot 0. Runs on 320 mB of steam a tick for 64 energy, while the buffer is
/// below 64.
pub const TURBINE_STEAM: f32 = 320.0;
pub const TURBINE_ENERGY: f32 = 64.0;
pub const TURBINE_WATER: f32 = 2.0;
pub const TURBINE_WATER_CAP: f32 = 4000.0;
/// Item id of the rotor that runs the turbine.
pub const TURBINE_ROTOR: &str = "rustyrails:turbine_rotor";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Turbine {
    /// 0 to 100, a moving average of the strokes made.
    pub output: f32,
    pub energy: f32,
}

impl Turbine {
    /// The gauge state: 0 below 30, 1 below 70, 2 above.
    pub fn gauge(&self) -> u32 {
        if self.output < 30.0 {
            0
        } else if self.output < 70.0 {
            1
        } else {
            2
        }
    }

    pub fn scaled(&self, size: u32) -> u32 {
        (self.output / 100.0 * size as f32).clamp(0.0, size as f32) as u32
    }

    /// `rotor` is slot 0, `steam` and `water` the two tanks (mB). The engine drains `energy`.
    pub fn tick(
        &mut self,
        rotor: &mut Slot,
        steam: &mut f32,
        water: &mut f32,
        world: &mut dyn World,
    ) -> Out {
        let mut out = Out::default();
        let produced = rotor.as_ref().is_some_and(|p| p.id == TURBINE_ROTOR)
            && self.energy < TURBINE_ENERGY
            && *steam >= TURBINE_STEAM;
        if produced {
            *steam -= TURBINE_STEAM;
            self.energy += TURBINE_ENERGY;
            if world.chance() >= 0.25 {
                *water = (*water + TURBINE_WATER).min(TURBINE_WATER_CAP);
            }
            if world.chance() < 0.005 {
                out.rotor_damage = true;
            }
        }
        self.output = (self.output * 49.0 + if produced { 100.0 } else { 0.0 }) / 50.0;
        out
    }
}

/// Water a rain-fed tank gains per 8 ticks, in mB. The rate is 10 mB times the humidity, halved when no
/// cell above can see the sky, and when it rains: tripled, or halved when snowy. Floored, at least 1.
pub fn rain_water(humidity: f32, sees_sky: bool, raining: bool, snowy: bool) -> f32 {
    let mut rate = 10.0 * humidity;
    if !sees_sky {
        rate /= 2.0;
    } else if raining {
        rate = if snowy { rate / 2.0 } else { rate * 3.0 };
    }
    rate.floor().max(1.0)
}
