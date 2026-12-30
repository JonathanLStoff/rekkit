//! Bees: their genes, how they mate, change and make things (`forestry.apiculture.genetics`).

pub mod alveary;
pub mod effects;
pub mod escritoire;
pub mod flowers;
pub mod hives;
pub mod housing;
pub mod locator;
pub mod species;

use crate::genetics::climate::{self, Humidity, Temperature};
use crate::genetics::{Allele, Genome, Kind, Value, below, coin, name_of, unit};
use crate::trees::Tree;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
pub use species::{ALLELES, BRANCHES, MUTATIONS, SPECIES};

/// The genes' places in a bee's genome (`EnumBeeChromosome` without its unused humidity).
pub mod slot {
    pub const SPECIES: usize = 0;
    pub const SPEED: usize = 1;
    pub const LIFESPAN: usize = 2;
    pub const FERTILITY: usize = 3;
    pub const HEAT_TOLERANCE: usize = 4;
    pub const NOCTURNAL: usize = 5;
    pub const WET_TOLERANCE: usize = 6;
    pub const TOLERANT_FLYER: usize = 7;
    pub const CAVE_DWELLING: usize = 8;
    pub const FLOWERS: usize = 9;
    pub const FLOWERING: usize = 10;
    pub const TERRITORY: usize = 11;
    pub const EFFECT: usize = 12;
    pub const COUNT: usize = 13;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jubilance {
    /// The housing's climate is the species' own.
    Climate,
    /// Nothing else lives in its territory.
    Hermit,
    Never,
}

/// A species of bees (`BeeDefinition`).
#[derive(Debug, PartialEq)]
pub struct Species {
    /// Its allele: "speciesForest".
    pub uid: &'static str,
    pub name: &'static str,
    pub binomial: &'static str,
    pub authority: &'static str,
    pub branch: &'static str,
    pub dominant: bool,
    /// The outline's and the body's colour.
    pub colours: [u32; 2],
    pub temperature: Temperature,
    pub humidity: Humidity,
    pub nocturnal: bool,
    pub glint: bool,
    pub secret: bool,
    pub counted: bool,
    pub jubilance: Jubilance,
    /// (item, chance of a cycle at speed 1).
    pub products: &'static [(&'static str, f32)],
    pub specialties: &'static [(&'static str, f32)],
    /// The genes that differ from the branch's.
    pub genes: &'static [(usize, &'static str)],
}

/// A branch of species and the genes that differ from the plainest bee's.
pub struct Branch {
    pub name: &'static str,
    pub scientific: &'static str,
    pub genes: &'static [(usize, &'static str)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Land {
    Forest,
    Plains,
    Nether,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition {
    Heat(Temperature, Temperature),
    Wet(Humidity, Humidity),
    Biome(Land),
    /// From a day to a day, (month, day) each, over the new year too.
    Dates((u8, u8), (u8, u8)),
    /// The block under the housing.
    Below(&'static str),
}

/// Two species whose child may be a third. `chance` is in percent.
#[derive(Debug, PartialEq)]
pub struct Mutation {
    pub parents: [&'static str; 2],
    pub result: &'static str,
    pub chance: f32,
    pub conditions: &'static [Condition],
    pub secret: bool,
}

/// The plainest bee's genes (`BeeBranchDefinition.getDefaultTemplate`).
const PLAIN: [&str; slot::COUNT] = [
    "speciesForest",
    "speedSlowest",
    "lifespanShorter",
    "fertilityNormal",
    "toleranceNone",
    "boolFalse",
    "toleranceNone",
    "boolFalse",
    "boolFalse",
    "flowersVanilla",
    "floweringSlowest",
    "territoryAverage",
    "effectNone",
];

pub fn species(uid: &str) -> &'static Species {
    let known = SPECIES.iter().find(|species| species.uid == uid);
    known.unwrap_or(&SPECIES[0])
}

/// The alleles only bees have.
pub fn alleles() -> Vec<Allele> {
    let named = |(uid, dominant): (&'static str, bool)| Allele {
        uid,
        dominant,
        value: Value::Name(uid),
    };
    let own = SPECIES
        .iter()
        .map(|species| (species.uid, species.dominant));
    own.chain(ALLELES.iter().copied()).map(named).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeeKind;

impl Kind for BeeKind {
    fn template(uid: &str) -> Vec<&'static Allele> {
        let species = species(uid);
        let mut genes = PLAIN;
        genes[slot::SPECIES] = species.uid;
        let branch = BRANCHES.iter().find(|branch| branch.name == species.branch);
        let branch = branch.map_or(&[][..], |branch| branch.genes);
        for (slot, gene) in branch.iter().chain(species.genes) {
            genes[*slot] = gene;
        }
        // Every name in the tables is an allele: `tables_hold` checks it.
        genes
            .iter()
            .filter_map(|uid| crate::genetics::allele(uid))
            .collect()
    }
}

pub type Genes = Genome<BeeKind>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caste {
    Queen,
    Princess,
    Drone,
    Larvae,
}

impl Caste {
    pub const ALL: [Self; 4] = [Self::Queen, Self::Princess, Self::Drone, Self::Larvae];

    pub const fn item(self) -> &'static str {
        match self {
            Self::Queen => "forestry:bee_queen_ge",
            Self::Princess => "forestry:bee_princess_ge",
            Self::Drone => "forestry:bee_drone_ge",
            Self::Larvae => "forestry:bee_larvae_ge",
        }
    }

    pub fn of(item: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|caste| caste.item() == item)
    }
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// One bee as its item saves it. A text that lacks a part is a fresh bee there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Saved")]
pub struct Bee {
    pub genome: Genes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mate: Option<Genes>,
    pub health: i32,
    pub max: i32,
    #[serde(skip_serializing_if = "is_true")]
    pub natural: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub generation: u32,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub analyzed: bool,
}

#[derive(Deserialize)]
struct Saved {
    genome: Genes,
    mate: Option<Genes>,
    health: Option<i32>,
    max: Option<i32>,
    #[serde(default = "yes")]
    natural: bool,
    #[serde(default)]
    generation: u32,
    #[serde(default)]
    analyzed: bool,
}

impl From<Saved> for Bee {
    fn from(saved: Saved) -> Self {
        let fresh = Self::new(saved.genome);
        Self {
            max: saved.max.unwrap_or(fresh.max),
            health: saved.health.unwrap_or(fresh.health),
            mate: saved.mate,
            natural: saved.natural,
            generation: saved.generation,
            analyzed: saved.analyzed,
            ..fresh
        }
    }
}

/// What a housing does to its bees; each part of it multiplies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Modifier {
    pub territory: f32,
    pub production: f32,
    pub mutation: f32,
    pub lifespan: f32,
    pub flowering: f32,
    pub decay: f32,
}

impl Modifier {
    pub const NONE: Self = Self {
        territory: 1.0,
        production: 1.0,
        mutation: 1.0,
        lifespan: 1.0,
        flowering: 1.0,
        decay: 1.0,
    };

    /// With a frame of this genetic decay.
    pub fn framed(self, decay: f32) -> Self {
        let doubled = if self.production < 10.0 { 2.0 } else { 1.0 };
        Self {
            production: self.production * doubled,
            decay: self.decay * decay,
            ..self
        }
    }
}

/// Why bees do not work, in the order the screens show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Trouble {
    NoSpace,
    NoDrone,
    NoQueen,
    IsRaining,
    NotNight,
    NotDay,
    NotGloomy,
    NotBright,
    NoSky,
    TooHot,
    TooCold,
    TooHumid,
    TooArid,
    NoFlower,
}

/// Something alive near a housing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Living {
    pub id: u32,
    pub sort: Sort,
    /// Pieces of apiarist armour worn.
    pub armour: u8,
    pub pos: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Player,
    Monster,
    Cow,
    Other,
}

/// The world around one housing, as its bees meet it. Boxes are low and high corners.
pub trait World {
    fn pos(&self) -> [i32; 3];
    /// The housing's own climate: an alveary changes it.
    fn climate(&self) -> (Temperature, Humidity);
    fn biome_climate(&self) -> (Temperature, Humidity);
    fn biome_is(&self, land: Land) -> bool;
    fn is_day(&self) -> bool;
    /// It rains, and it can rain here.
    fn raining(&self) -> bool;
    /// The light just above the housing: the brighter of a block's and the sky's at this hour.
    fn block_light(&self) -> i32;
    /// Or the dimension has none.
    fn sees_sky(&self) -> bool;
    fn time(&self) -> i64;
    /// Today, (month, day).
    fn date(&self) -> (u8, u8);
    fn block(&self, pos: [i32; 3]) -> String;
    /// Whether the housings between a bee's housing and the ground are looked through.
    fn is_housing(&self, pos: [i32; 3]) -> bool;
    fn find_flower(&self, kind: &str, low: [i32; 3], high: [i32; 3]) -> Option<[i32; 3]>;

    fn researched(&self, mutation: &Mutation) -> bool;
    fn discovered(&mut self, mutation: &Mutation);

    /// The pollen of the leaf at `pos`.
    fn pollen_at(&mut self, _pos: [i32; 3]) -> Option<Tree> {
        None
    }
    /// Whether the leaf at `pos` took the pollen.
    fn pollinate(&mut self, _pos: [i32; 3], _pollen: &Tree) -> bool {
        false
    }
    /// Whether an alveary's sieve kept the pollen.
    fn sift(&mut self, _pollen: &Tree) -> bool {
        false
    }

    fn living(&mut self, low: [f64; 3], high: [f64; 3]) -> Vec<Living>;
    fn hurt(&mut self, id: u32, amount: f32, cause: &'static str);
    fn ignite(&mut self, id: u32, seconds: i32);
    fn potion(&mut self, id: u32, effect: &'static str, ticks: i32);
    fn experience(&mut self, id: u32, points: i32);
    /// The monster runs from players from now on.
    fn repel(&mut self, id: u32);
    fn become_mooshroom(&mut self, id: u32);
    /// Items on the ground: (entity, item id, place).
    fn dropped(&mut self, low: [f64; 3], high: [f64; 3]) -> Vec<(u32, String, [f64; 3])>;
    fn take_one(&mut self, id: u32) -> bool;
    fn spawn(&mut self, mob: &'static str, at: [f64; 3]);
    fn explode(&mut self, at: [f64; 3], force: f32);
    fn sound(&mut self, sound: &'static str, volume: f32);

    fn set_block(&mut self, pos: [i32; 3], block: &str) -> bool;
    fn is_replaceable(&self, pos: [i32; 3]) -> bool;
    fn solid_top(&self, pos: [i32; 3]) -> bool;
    fn hardness(&self, pos: [i32; 3]) -> f32;
    fn open_sky(&self, pos: [i32; 3]) -> bool;
    fn highest(&self) -> i32;
    /// Asks the block, a plant that grows by itself, to grow after five ticks; false if it is none.
    fn hurry(&mut self, pos: [i32; 3]) -> bool;
    fn grow_mushroom(&mut self, pos: [i32; 3]) -> bool;
}

/// Beekeeping mode NORMAL: a tired line ends after about this many generations.
const TIRED_AFTER: u32 = 96;

impl Bee {
    pub fn new(genome: Genes) -> Self {
        let health = genome.int(slot::LIFESPAN);
        Self {
            genome,
            mate: None,
            health,
            max: health,
            natural: true,
            generation: 0,
            analyzed: false,
        }
    }

    pub fn of(uid: &str) -> Self {
        Self::new(Genes::of(uid))
    }

    /// A bee of two species' genes, the first ones active unless recessive (`templateAsGenome`).
    pub fn cross(primary: &str, secondary: &str) -> Self {
        let mut genome = Genes::of(primary);
        let other = Genes::of(secondary);
        for (gene, other) in genome.slots.iter_mut().zip(other.slots) {
            gene.secondary = other.primary;
        }
        Self::new(genome)
    }

    /// The species that shows.
    pub fn species(&self) -> &'static Species {
        species(self.genome.name(slot::SPECIES))
    }

    pub fn hidden_species(&self) -> &'static Species {
        species(name_of(self.genome.inactive(slot::SPECIES)))
    }

    /// Grows older by a cycle; a housing that multiplies the lifespan makes that slower.
    pub fn age(&mut self, rng: &mut XorShift64, lifespan: f32) {
        if lifespan < 0.001 {
            self.health = 0;
            return;
        }
        let mut left = 1.0 / lifespan;
        while left > 1.0 && self.health > 0 {
            self.health -= 1;
            left -= 1.0;
        }
        if unit(rng) < left {
            self.health = (self.health - 1).max(0);
        }
    }

    /// Its territory as the housing stretches it.
    pub fn territory(&self, modifier: &Modifier) -> [f32; 3] {
        let area = self.genome.area(slot::TERRITORY);
        area.map(|side| (side as f32 * modifier.territory).max(1.0))
    }

    /// The box round `at` in which its effect works.
    pub fn reach(&self, at: [i32; 3], modifier: &Modifier) -> ([f64; 3], [f64; 3]) {
        let area = self.territory(modifier);
        let low = std::array::from_fn(|i| f64::from(at[i]) - 0.5 * f64::from(area[i]));
        (low, std::array::from_fn(|i| low[i] + f64::from(area[i])))
    }

    pub fn stands(&self, temperature: Temperature, humidity: Humidity) -> bool {
        let species = self.species();
        let genes = &self.genome;
        climate::stands_heat(
            temperature,
            species.temperature,
            genes.tolerance(slot::HEAT_TOLERANCE),
        ) && climate::stands_wet(
            humidity,
            species.humidity,
            genes.tolerance(slot::WET_TOLERANCE),
        )
    }

    /// What keeps it from working here (`Bee.getCanWork`).
    pub fn troubles(&self, world: &dyn World) -> Vec<Trouble> {
        let (species, genes) = (self.species(), &self.genome);
        let nocturnal = genes.flag(slot::NOCTURNAL);
        let by_day = !species.nocturnal || nocturnal;
        let by_night = species.nocturnal || nocturnal;
        let mut found = Vec::new();
        if world.raining() && !genes.flag(slot::TOLERANT_FLYER) {
            found.push(Trouble::IsRaining);
        }
        if world.is_day() {
            if !by_day {
                found.push(Trouble::NotNight);
            }
        } else if !by_night {
            found.push(Trouble::NotDay);
        }
        if world.block_light() > 11 {
            if !by_day {
                found.push(Trouble::NotGloomy);
            }
        } else if !by_night {
            found.push(Trouble::NotBright);
        }
        if !genes.flag(slot::CAVE_DWELLING) && !world.sees_sky() {
            found.push(Trouble::NoSky);
        }
        let (temperature, humidity) = world.climate();
        if !climate::stands_heat(
            temperature,
            species.temperature,
            genes.tolerance(slot::HEAT_TOLERANCE),
        ) {
            found.push(if species.temperature > temperature {
                Trouble::TooCold
            } else {
                Trouble::TooHot
            });
        }
        if !climate::stands_wet(
            humidity,
            species.humidity,
            genes.tolerance(slot::WET_TOLERANCE),
        ) {
            found.push(if species.humidity > humidity {
                Trouble::TooArid
            } else {
                Trouble::TooHumid
            });
        }
        found
    }

    fn jubilant(&self, species: &Species, world: &mut dyn World, modifier: &Modifier) -> bool {
        match species.jubilance {
            Jubilance::Climate => world.climate() == (species.temperature, species.humidity),
            Jubilance::Hermit => {
                let (low, high) = self.reach(world.pos(), modifier);
                world.living(low, high).is_empty()
            }
            Jubilance::Never => false,
        }
    }

    /// What a cycle makes, one of each item (`Bee.produceStacks`).
    pub fn produce(
        &mut self,
        rng: &mut XorShift64,
        world: &mut dyn World,
        modifier: &Modifier,
    ) -> Vec<&'static str> {
        let (first, second) = (self.species(), self.hidden_species());
        let pushed = modifier.production;
        if pushed > 16.0 && unit(rng) * 100.0 < 0.01 * (pushed * pushed - 100.0) {
            self.natural = false;
        }
        let speed = self.genome.float(slot::SPEED) * pushed;
        let mut made = Vec::new();
        let mut draw = |chance: f32| unit(rng) < chance * speed;
        made.extend(first.products.iter().filter(|(_, p)| draw(*p)));
        // The hidden species' chance is halved and rounded: under a whole one it gives nothing.
        let hidden = |p: f32| (p / 2.0 + 0.5).floor();
        made.extend(second.products.iter().filter(|(_, p)| draw(hidden(*p))));
        if self.jubilant(first, world, modifier) && self.jubilant(second, world, modifier) {
            made.extend(first.specialties.iter().filter(|(_, p)| draw(*p)));
        }
        made.into_iter().map(|(item, _)| item).collect()
    }

    fn child(
        &self,
        mate: &Genes,
        generation: u32,
        rng: &mut XorShift64,
        world: &mut dyn World,
        modifier: &Modifier,
    ) -> Self {
        let own = &self.genome;
        let one = mutated(own, mate, rng, world, modifier);
        let two = mutated(mate, own, rng, world, modifier);
        let genes = Genes::mix(
            rng,
            one.as_ref().unwrap_or(own),
            two.as_ref().unwrap_or(mate),
        );
        Self {
            natural: self.natural,
            generation,
            ..Self::new(genes)
        }
    }

    /// Its drones, as many as its fertility, and its princess, if the line is not too tired. None if it never mated.
    pub fn offspring(
        &self,
        rng: &mut XorShift64,
        world: &mut dyn World,
        modifier: &Modifier,
    ) -> Vec<(Caste, Self)> {
        let Some(mate) = &self.mate else {
            return Vec::new();
        };
        let mut born = Vec::new();
        let tired = !self.natural
            && self.generation > TIRED_AFTER + (below(rng, 6) + below(rng, 6)) as u32
            && unit(rng) < 0.02 * modifier.decay;
        if !tired {
            let princess = self.child(mate, self.generation + 1, rng, world, modifier);
            born.push((Caste::Princess, princess));
        }
        for _ in 0..self.genome.int(slot::FERTILITY).max(1) {
            let mut drone = self.child(mate, 0, rng, world, modifier);
            drone.natural = true;
            born.push((Caste::Drone, drone));
        }
        born
    }
}

impl Condition {
    pub fn holds(&self, world: &dyn World) -> bool {
        let (temperature, humidity) = world.biome_climate();
        match *self {
            Self::Heat(low, high) => (low..=high).contains(&temperature),
            Self::Wet(low, high) => (low..=high).contains(&humidity),
            Self::Biome(land) => world.biome_is(land),
            Self::Dates(from, to) => {
                let today = world.date();
                if from <= to {
                    (from..=to).contains(&today)
                } else {
                    today >= from || today <= to
                }
            }
            Self::Below(block) => {
                let [x, y, z] = world.pos();
                let mut down = (1..=y + 64).map(|step| [x, y - step, z]);
                down.find(|pos| !world.is_housing(*pos))
                    .is_some_and(|pos| world.block(pos) == block)
            }
        }
    }
}

impl Mutation {
    pub fn of(&self, one: &str, two: &str) -> bool {
        self.parents == [one, two] || self.parents == [two, one]
    }

    /// Its name in a breeder's book.
    pub fn key(&self) -> String {
        format!("{}-{}={}", self.parents[0], self.parents[1], self.result)
    }
}

/// The genes of a new species, if the two parents' species give one here (`Bee.mutateSpecies`).
fn mutated(
    one: &Genes,
    two: &Genes,
    rng: &mut XorShift64,
    world: &mut dyn World,
    modifier: &Modifier,
) -> Option<Genes> {
    let (first, second) = if coin(rng) { (one, two) } else { (two, one) };
    let first = name_of(first.slots[slot::SPECIES].primary);
    let second = name_of(second.slots[slot::SPECIES].secondary);
    let mut candidates: Vec<_> = MUTATIONS.iter().filter(|m| m.of(first, second)).collect();
    for at in (1..candidates.len()).rev() {
        candidates.swap(at, below(rng, at as i32 + 1) as usize);
    }
    for mutation in candidates {
        let chance = mutation.chance * modifier.mutation;
        if chance <= 0.0 || !mutation.conditions.iter().all(|c| c.holds(world)) {
            continue;
        }
        // A researched one comes half as often again, by five percent at most.
        let more = if world.researched(mutation) {
            (chance * 0.5).min(5.0)
        } else {
            0.0
        };
        if chance + more > unit(rng) * 100.0 {
            world.discovered(mutation);
            return Some(Genes::of(mutation.result));
        }
    }
    None
}
