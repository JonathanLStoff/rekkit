//! The crop block's state (`TileEntityCrop`): its tick, clicks, harvest, crossing, weeds,
//! trampling, fertilizer, hydration and weed-ex. Pure: the hooks read an `Around` from the
//! world, apply what the methods return and write the plant back.

use super::cards::{self, Card, Rule, DIRT, FARMLAND, GRASS, SOUL_SAND, TERRA_BLOCK};
use super::seeds::{self, BaseSeed, Seed, Stack};
use serde::{Deserialize, Serialize};

/// A random source: `rng(n)` is a number under `n`.
pub type Rng<'a> = &'a mut dyn FnMut(u32) -> u32;

/// Sides of `Around::cells` and `Spread::side`: the Java x-1, x+1, z-1, z+1.
pub const WEST: usize = 0;
pub const EAST: usize = 1;
pub const NORTH: usize = 2;
pub const SOUTH: usize = 3;

/// `TileEntityCrop.tickRate`.
const TICK_RATE: i32 = 256;
/// Doubled sticks (`Ic2Items.crop`) given back from a bare spot; the id is a guess.
const CROP_STICKS: &str = "inrustrialcraft_2:crop";
/// Most drops one harvest rolls (shortcut: the Java has no cap; this only stops a very long run).
const MAX_DROPS: i32 = 64;
const WEED: &str = "weed";

/// A uniform float in [0, 1) (the Java `nextFloat`).
pub fn unit(rng: Rng<'_>) -> f32 {
    rng(1_000_000) as f32 / 1_000_000.0
}

/// A number under `n`, as an `i32`.
pub fn roll(rng: Rng<'_>, n: u32) -> i32 {
    rng(n) as i32
}

/// What a neighbouring block is, as the hook reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Cell {
    /// A crop tile (planted, or empty when `card` is None).
    Crop(Plant),
    /// Air, with the block below it.
    Air { ground: String },
    /// Anything else.
    #[default]
    Other,
}

/// The world around one crop, read by the hook before each tick and click.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Around {
    /// Light at the crop.
    pub light: i32,
    /// Meta of the block below the crop (`h(x, y - 1, z)`).
    pub below_meta: i32,
    /// The block below the crop, by id.
    pub block_below: String,
    /// Biome humidity and nutrient bonuses (`Crops.get*BiomeBonus`).
    pub biome_humidity: i32,
    pub biome_nutrients: i32,
    /// Dirt at y-2, y-3, y-4 counted from y-2 with no gap (0-3).
    pub dirt_below: i32,
    /// The crop's height `y`.
    pub y: i32,
    /// Whether the block above is open to the sky.
    pub sky_above: bool,
    /// Solid blocks or crops among the 2x2 at this level (0-4).
    pub blocked: i32,
    /// West, east, north, south.
    pub cells: [Cell; 4],
}

/// The entity that touches or clicks a crop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Mob,
    Player { sneaking: bool },
    Other,
}

/// A change to a neighbour, for the hook to apply.
#[derive(Debug, Clone, PartialEq)]
pub enum Spread {
    /// The crop at `side` becomes a weed; `plant` is its new state (storages kept).
    Crop { side: usize, plant: Plant },
    /// Air at `side` over grass-like ground: the ground becomes grass and short grass grows on it.
    Ground { side: usize },
}

/// What a collision did: poison for the entity (ticks), and whether the ground under the crop
/// becomes dirt.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contact {
    pub trampled: bool,
    pub poison: Option<i32>,
}

/// What a click did: poison for the entity (ticks), and the items to drop.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Click {
    pub poison: Option<i32>,
    pub items: Vec<Stack>,
}

/// The saved state of one crop (`TileEntityCrop`). Every field is serialised.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plant {
    /// The card name (`id`); None for an empty spot (`id < 0`).
    pub card: Option<String>,
    pub size: i32,
    /// `statGrowth`, `statGain`, `statResistance`, `scanLevel`.
    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub scan: i32,
    pub growth_points: i32,
    /// `nutrientStorage`, `waterStorage`, `exStorage`.
    pub nutrients: i32,
    pub water: i32,
    pub ex: i32,
    /// The environment as last sampled: humidity, nutrients, air quality (-1 unknown).
    pub humidity: i32,
    pub env_nutrients: i32,
    pub air: i32,
    /// Position in the 1024-tick environment cycle.
    pub ticker: i32,
    /// Doubled sticks (double crop sticks were used on it).
    pub upgraded: bool,
}

impl Default for Plant {
    fn default() -> Self {
        Self {
            card: None,
            size: 0,
            growth: 0,
            gain: 0,
            resistance: 0,
            scan: 0,
            growth_points: 0,
            nutrients: 0,
            water: 0,
            ex: 0,
            humidity: -1,
            env_nutrients: -1,
            air: -1,
            ticker: 0,
            upgraded: false,
        }
    }
}

impl Plant {
    /// The card of this crop, if any.
    pub fn card(&self) -> Option<&'static Card> {
        self.card.as_deref().and_then(cards::card)
    }

    /// `reset()`: the spot is empty again. Nutrient, water and ex storage stay.
    pub fn reset(&mut self) {
        self.card = None;
        self.size = 0;
        self.growth = 0;
        self.gain = 0;
        self.resistance = 0;
        self.scan = 0;
        self.humidity = -1;
        self.env_nutrients = -1;
        self.air = -1;
        self.growth_points = 0;
        self.upgraded = false;
    }

    /// `hasEx()`.
    pub fn has_ex(&self) -> bool {
        self.ex > 0
    }

    /// `isWeed`: size 2 or more, and a weed card or growth 24 or more. Venomilia: size 5, growth 8.
    pub fn is_weed(&self) -> bool {
        let Some(card) = self.card() else {
            return false;
        };
        if card.rule == Rule::Venomilia {
            return self.size == 5 && self.growth >= 8;
        }
        // Java quirk kept: any crop with growth 24 or more counts as a weed and spreads.
        self.size >= 2 && (card.name == WEED || self.growth >= 24)
    }

    /// Redwheat at size 7 emits redstone.
    pub fn emits_redstone(&self) -> bool {
        self.size == 7 && self.card.as_deref() == Some("redwheat")
    }

    /// `getEmittedLight`: 7 with redstone, else 0.
    pub fn emitted_light(&self) -> i32 {
        if self.emits_redstone() {
            7
        } else {
            0
        }
    }

    /// `canGrow(this)` of a card, with the stored nutrients.
    fn grows(&self, card: &Card, env: &Around) -> bool {
        card.can_grow(self.size, env.light, self.env_nutrients, &env.block_below)
    }

    /// Whether the next `tick` looks at what is around it; the others only count.
    pub fn is_due(&self) -> bool {
        (self.ticker + 1) % TICK_RATE == 0
    }

    /// `getHumidity`, `getNutrients`, `getAirQuality`: a value still -1 is sampled now, as the getters do.
    fn resolve_env(&mut self, env: &Around) {
        if self.humidity == -1 {
            self.humidity = sample_humidity(self, env);
        }
        if self.env_nutrients == -1 {
            self.env_nutrients = sample_nutrients(self, env);
        }
        if self.air == -1 {
            self.air = sample_air(env);
        }
    }

    /// `tick()` (server side): samples the environment on its cycle, then runs the unplanted
    /// roll, the card's tick, growth, storage decay and weed spread. Returns a neighbour change.
    /// Called each game tick; the plant itself moves once in `TICK_RATE` of them.
    pub fn tick(&mut self, env: &Around, rng: Rng<'_>) -> Option<Spread> {
        let period = TICK_RATE * 4;
        self.ticker = (self.ticker + 1) % period;
        if self.ticker == 0 {
            self.humidity = sample_humidity(self, env);
        }
        if (self.ticker + TICK_RATE) % period == 0 {
            self.env_nutrients = sample_nutrients(self, env);
        }
        if (self.ticker + 2 * TICK_RATE) % period == 0 {
            self.air = sample_air(env);
        }
        if self.ticker % TICK_RATE != 0 {
            return None;
        }

        if self.card.is_none() && (!self.upgraded || !self.attempt_crossing(env, rng)) {
            if roll(rng, 100) != 0 || self.has_ex() {
                if self.ex > 0 && roll(rng, 10) == 0 {
                    self.ex -= 1;
                }
                return None;
            }
            self.reset();
            self.card = Some(WEED.to_string());
            self.size = 1;
        }
        self.resolve_env(env);
        let card = self.card()?;

        // The wart cards: half growth on their own block, and the other wart by a 1 in 300 roll.
        let half = match card.rule {
            Rule::NetherWart | Rule::TerraWart => {
                let (own, other, to) = if card.rule == Rule::NetherWart {
                    (SOUL_SAND, TERRA_BLOCK, "terra_wart")
                } else {
                    (TERRA_BLOCK, SOUL_SAND, "nether_wart")
                };
                if env.block_below == own && self.grows(card, env) {
                    true
                } else {
                    if env.block_below == other && roll(rng, 300) == 0 {
                        self.card = Some(to.to_string());
                    }
                    false
                }
            }
            _ => false,
        };
        if half {
            let rate = self.growth_rate(card, rng);
            self.growth_points += rate / 2;
        }

        if let Some(card) = self.card() {
            if self.grows(card, env) {
                // Java evaluates the old points before the rate, so a reset keeps them.
                let before = self.growth_points;
                let rate = self.growth_rate(card, rng);
                self.growth_points = before + rate;
                if self.card.is_some() && self.growth_points >= card.growth_duration(self.size) {
                    self.growth_points = 0;
                    self.size += 1;
                }
            }
        }

        if self.nutrients > 0 {
            self.nutrients -= 1;
        }
        if self.water > 0 {
            self.water -= 1;
        }

        if self.is_weed() && roll(rng, 50) - self.growth <= 2 {
            return self.generate_weed(env, rng);
        }
        None
    }

    /// `calcGrowthRate()`: the points of one tick. A very poor environment with low resistance
    /// resets the crop, and the rate is 0.
    fn growth_rate(&mut self, card: &Card, rng: Rng<'_>) -> i32 {
        let mut base = 3 + roll(rng, 7) + self.growth;
        let need = ((card.tier - 1) * 4 + self.growth + self.gain + self.resistance).max(0);
        let have = card.influence(self.humidity, self.env_nutrients, self.air) * 5;
        if have >= need {
            base = base * (100 + (have - need)) / 100;
        } else {
            let neg = (need - have) * 4;
            if neg > 100 && roll(rng, 32) > self.resistance {
                self.reset();
                return 0;
            }
            base = (base * (100 - neg) / 100).max(0);
        }
        base
    }

    /// `generateWeed()`: the target is west (pick 1) or north (pick 3). Picks 0 and 2 land on
    /// this crop, a weed, which is left alone.
    fn generate_weed(&self, env: &Around, rng: Rng<'_>) -> Option<Spread> {
        let side = match roll(rng, 4) {
            1 => WEST,
            3 => NORTH,
            _ => return None,
        };
        match &env.cells[side] {
            Cell::Crop(target) => {
                let takes = target.card.is_none()
                    || (!target.is_weed()
                        && roll(rng, 32) >= target.resistance
                        && !target.has_ex());
                if !takes {
                    return None;
                }
                let mut growth = self.growth.max(target.growth);
                if growth < 31 && roll(rng, 2) == 1 {
                    growth += 1;
                }
                let mut plant = target.clone();
                plant.reset();
                plant.card = Some(WEED.to_string());
                plant.size = 1;
                plant.growth = growth;
                Some(Spread::Crop { side, plant })
            }
            Cell::Air { ground } if matches!(ground.as_str(), DIRT | GRASS | FARMLAND) => {
                Some(Spread::Ground { side })
            }
            _ => None,
        }
    }

    /// `attemptCrossing()`: an upgraded empty spot next to two or more mature crops (size 3+)
    /// may take a cross. The neighbour test (`askCropJoinCross`) is not read; size 3+ is the
    /// `canCross` default.
    pub fn attempt_crossing(&mut self, env: &Around, rng: Rng<'_>) -> bool {
        if roll(rng, 3) != 0 {
            return false;
        }
        let parents: Vec<&Plant> = env
            .cells
            .iter()
            .filter_map(|c| match c {
                Cell::Crop(p) if p.card.is_some() && p.size >= 3 => Some(p),
                _ => None,
            })
            .collect();
        if parents.len() < 2 {
            return false;
        }

        let mut pool: Vec<(&'static Card, i32)> = Vec::new();
        for card in cards::CARDS
            .iter()
            .filter(|c| c.id > 0 && self.grows(c, env))
        {
            let ratio: i32 = parents
                .iter()
                .filter_map(|p| p.card())
                .map(|b| cards::cross_ratio(card, b))
                .sum();
            pool.push((card, ratio));
        }
        let total: i32 = pool.iter().map(|&(_, r)| r).sum();
        // Shortcut: the Java calls nextInt(0) here and throws; the spot is left as it is.
        if total <= 0 {
            return false;
        }
        let mut pick = roll(rng, total as u32);
        let mut chosen = None;
        for &(card, ratio) in &pool {
            if ratio > 0 && ratio > pick {
                chosen = Some(card);
                break;
            }
            pick -= ratio;
        }
        let Some(card) = chosen else {
            return false;
        };

        let n = parents.len() as i32;
        let (mut growth, mut gain, mut resistance) = (0, 0, 0);
        for p in &parents {
            growth += p.growth;
            gain += p.gain;
            resistance += p.resistance;
        }
        self.upgraded = false;
        self.card = Some(card.name.to_string());
        self.size = 1;
        self.growth = (growth / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        self.gain = (gain / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        self.resistance = (resistance / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        true
    }

    /// `leftclick`: a bare spot gives back doubled sticks; a weed resets; other cards pick.
    pub fn left_click(&mut self, player: Entity, rng: Rng<'_>) -> Click {
        let mut click = Click::default();
        if self.card.is_none() {
            if self.upgraded {
                self.upgraded = false;
                click.items.push(Stack::plain(CROP_STICKS, 1));
            }
            return click;
        }
        if self.card().is_some_and(|c| c.rule == Rule::Weed) {
            self.reset();
        } else {
            click.poison = self.pre_click(player, rng);
            click.items = self.pick(true, rng);
        }
        click
    }

    /// `rightclick` of the card (the held-item chain is the hook's): a harvest.
    pub fn right_click(&mut self, player: Entity, rng: Rng<'_>) -> Click {
        let mut click = Click::default();
        if self.card.is_some() {
            click.poison = self.pre_click(player, rng);
            click.items = self.harvest(rng).1;
        }
        click
    }

    /// Venomilia's sting comes before its click for a non-sneaking player.
    fn pre_click(&mut self, player: Entity, rng: Rng<'_>) -> Option<i32> {
        if player == (Entity::Player { sneaking: false }) {
            self.sting(player, rng)
        } else {
            None
        }
    }

    /// Venomilia at size 5 stings: poison for `(random(10) + 5) * 20` ticks, and the crop drops
    /// to size 4. A sneaking player is stung only on a 1 in 50 roll (`nextInt(50) != 0` escapes).
    fn sting(&mut self, entity: Entity, rng: Rng<'_>) -> Option<i32> {
        let venomilia = self.card().is_some_and(|c| c.rule == Rule::Venomilia);
        if !venomilia || self.size != 5 {
            return None;
        }
        if entity == Entity::Other {
            return None;
        }
        if entity == (Entity::Player { sneaking: true }) && roll(rng, 50) != 0 {
            return None;
        }
        self.size = 4;
        Some((roll(rng, 10) + 5) * 20)
    }

    /// `onEntityCollision`: Venomilia stings; a mob may trample the crop.
    pub fn collide(&mut self, entity: Entity, rng: Rng<'_>) -> Contact {
        let poison = self.sting(entity, rng);
        let trampled = match self.card() {
            Some(card) if card.collides() && entity == Entity::Mob => self.trample(rng),
            _ => false,
        };
        Contact { trampled, poison }
    }

    /// `calcTrampling()`: a 1 in 100 roll, then a roll over 40 beats the resistance; the spot empties.
    fn trample(&mut self, rng: Rng<'_>) -> bool {
        if roll(rng, 100) == 0 && roll(rng, 40) > self.resistance {
            self.reset();
            true
        } else {
            false
        }
    }

    /// `harvest`: the card's drops, one per loop of the gain chance (each stack may grow by 1
    /// on a `statGain` roll), then the after-harvest size. Returns whether it harvested.
    fn harvest(&mut self, rng: Rng<'_>) -> (bool, Vec<Stack>) {
        let Some(card) = self.card() else {
            return (false, Vec::new());
        };
        if !card.can_harvest(self.size) {
            return (false, Vec::new());
        }
        let mut chance = card.gain_chance() * 1.03f32.powi(self.gain);
        let mut drops = 0;
        while chance > 0.0 && drops < MAX_DROPS {
            drops += 1;
            chance -= unit(rng);
        }
        let mut items = Vec::new();
        for _ in 0..drops {
            if let Some((item, count)) = card.gain_drop(self.size, rng) {
                let bonus = i32::from(roll(rng, 100) <= self.gain);
                items.push(Stack::plain(item, count + bonus));
            }
        }
        self.size = card.after_harvest_size(self.size, rng);
        (true, items)
    }

    /// `pick(manual)`: harvests if it can, drops seeds on the seed rolls, then empties the spot.
    pub fn pick(&mut self, manual: bool, rng: Rng<'_>) -> Vec<Stack> {
        let Some(card) = self.card() else {
            return Vec::new();
        };
        let (harvested, mut items) = self.harvest(rng);
        let first = card.seed_chance(self.size) * 1.1f32.powi(self.resistance);
        let mut n_seeds = 0;
        if harvested {
            if unit(rng) <= (first + 1.0) * 0.8 {
                n_seeds += 1;
            }
            let mut chance = card.seed_chance(self.size) + self.growth as f32 / 100.0;
            if !manual {
                chance *= 0.8;
            }
            // The loop starts at 23 in the Java (UNCLEAR whether intended).
            for _ in 23..self.gain {
                chance *= 0.95;
            }
            if unit(rng) <= chance {
                n_seeds += 1;
            }
        } else if unit(rng) <= first * 1.5 {
            n_seeds += 1;
        }
        for _ in 0..n_seeds {
            items.push(seeds::seed_drop(
                card,
                self.growth,
                self.gain,
                self.resistance,
                self.scan,
                rng,
            ));
        }
        self.reset();
        items
    }

    /// `tryPlantIn`: a seed of a card with id above 0 takes an empty, not upgraded spot where
    /// the card can grow. The spot keeps its storages.
    pub fn plant(&mut self, seed: &Seed, size: i32, env: &Around) -> bool {
        let Some(card) = cards::card(&seed.card) else {
            return false;
        };
        if self.card.is_some() || self.upgraded || card.id <= 0 || size <= 0 {
            return false;
        }
        self.resolve_env(env);
        if !self.grows(card, env) {
            return false;
        }
        self.reset();
        self.card = Some(card.name.to_string());
        self.size = size;
        self.growth = seed.growth;
        self.gain = seed.gain;
        self.resistance = seed.resistance;
        self.scan = seed.scan;
        true
    }

    /// `applyBaseSeed`'s planting: a base seed plants its card at its size, with scan 0.
    pub fn plant_base(&mut self, base: &BaseSeed, env: &Around) -> bool {
        let seed = Seed {
            card: base.card.to_string(),
            growth: base.growth,
            gain: base.gain,
            resistance: base.resistance,
            scan: 0,
        };
        self.plant(&seed, base.size, env)
    }

    /// `applyFertilizer(manual)`: refused at 100 nutrients or more; manual adds 100, automatic 90.
    pub fn apply_fertilizer(&mut self, manual: bool) -> bool {
        if self.nutrients >= 100 {
            return false;
        }
        self.nutrients += if manual { 100 } else { 90 };
        true
    }

    /// `applyHydration(manual, cell)`: takes water from a cell holding `cell_water`. Manual fills
    /// to 200, automatic to 180. Returns the water taken (0 when none); the hook drains the cell.
    pub fn apply_hydration(&mut self, manual: bool, cell_water: i32) -> i32 {
        if !(manual || self.water < 180) || self.water >= 200 {
            return 0;
        }
        let want = if manual {
            200 - self.water
        } else {
            180 - self.water
        };
        let apply = want.min(cell_water).max(0);
        self.water += apply;
        apply
    }

    /// `applyWeedEx(manual)`: adds 50 ex (refused at 150, and at 100 when manual). Then a 1 in 3
    /// roll (1 in 5 manual) on a crop with ex 75 or more lowers one stat: case 0 growth, gain,
    /// resistance; case 1 gain, resistance; otherwise resistance. Each stops at 0.
    pub fn apply_weed_ex(&mut self, manual: bool, rng: Rng<'_>) -> bool {
        if !((self.ex < 100 || !manual) && self.ex < 150) {
            return false;
        }
        self.ex += 50;
        let triggered = roll(rng, if manual { 5 } else { 3 }) == 0;
        if triggered && self.ex >= 75 && self.card().is_some_and(|c| c.id > 0) {
            let step = roll(rng, 5);
            if step == 0 {
                lower(&mut self.growth);
            }
            if step <= 1 {
                lower(&mut self.gain);
            }
            lower(&mut self.resistance);
        }
        true
    }
}

/// `updateHumidity()`.
fn sample_humidity(plant: &Plant, env: &Around) -> i32 {
    let mut value = env.biome_humidity;
    if env.below_meta >= 7 {
        value += 2;
    }
    if plant.water >= 5 {
        value += 2;
    }
    value + (plant.water + 24) / 25
}

/// `updateNutrients()`.
fn sample_nutrients(plant: &Plant, env: &Around) -> i32 {
    env.biome_nutrients + env.dirt_below + (plant.nutrients + 19) / 20
}

/// `updateAirQuality()`: height 0-4, plus the fresh part of the 2x2, plus 2 under open sky.
fn sample_air(env: &Around) -> i32 {
    let height = ((env.y - 64) / 15).clamp(0, 4);
    let fresh = 9 - env.blocked;
    let sky = if env.sky_above { 2 } else { 0 };
    height + fresh / 2 + sky
}

fn lower(stat: &mut i32) {
    if *stat > 0 {
        *stat -= 1;
    }
}
