//! Butterflies: their genes, when they fly, what they give and where one turns up (`forestry.lepidopterology`).

pub mod species;

use crate::genetics::climate::{self, Humidity, Temperature};
use crate::genetics::{Allele, Genome, Kind, Value, below, name_of, unit};
use crate::trees::{Saved, allele};
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

pub use species::SPECIES;

/// `EnumButterflyChromosome`, in order.
pub mod slot {
    pub const SPECIES: usize = 0;
    pub const SIZE: usize = 1;
    pub const SPEED: usize = 2;
    pub const LIFESPAN: usize = 3;
    pub const METABOLISM: usize = 4;
    pub const FERTILITY: usize = 5;
    pub const HEAT_TOLERANCE: usize = 6;
    pub const WET_TOLERANCE: usize = 7;
    pub const NOCTURNAL: usize = 8;
    pub const TOLERANT_FLYER: usize = 9;
    pub const FIRE_RESIST: usize = 10;
    pub const FLOWERS: usize = 11;
    pub const EFFECT: usize = 12;
    pub const TERRITORY: usize = 13;
    pub const COUNT: usize = 14;
}

/// Ticks between two matings, or two pollinations.
pub const COOLDOWN: i32 = 1500;
/// Exhaustion at which one that can still fly looks for a rest.
pub const EXHAUSTION_REST: i32 = 1000;
/// Exhaustion past which it starts to take damage.
pub const EXHAUSTION_CONSUMPTION: i32 = 100_000;
pub const MAX_LIFESPAN: i32 = 168_000;
/// Butterflies in a world past which none spawn from leaves or lay.
pub const SPAWN_LIMIT: usize = 100;
/// Butterflies in a world past which none leave a dropped item.
pub const ENTITY_LIMIT: usize = 1000;

/// `EnumButterflyState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Flying,
    Gliding,
    Rising,
    Resting,
    Hover,
}

impl State {
    pub fn moves(self) -> bool {
        matches!(self, Self::Flying | Self::Gliding | Self::Rising)
    }
}

/// The `BiomeDictionary` types a species spawns in. 4.2.16 gives no species any, so there is none to name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Land {}

impl Land {
    pub fn holds(self, _biome: &str) -> bool {
        match self {}
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub uid: &'static str,
    pub name: &'static str,
    pub binomial: &'static str,
    /// Its genus, as the analyzer prints it.
    pub branch: &'static str,
    pub dominant: bool,
    pub rarity: f32,
    /// Of its serum.
    pub colour: u32,
    /// How near a player may come before it flees.
    pub flight_distance: f32,
    pub nocturnal: bool,
    pub temperature: Temperature,
    pub humidity: Humidity,
    /// Empty is anywhere.
    pub biomes: &'static [Land],
    /// (item, chance) of the butterfly and of its caterpillar.
    pub loot: &'static [(&'static str, f32)],
    pub caterpillar_loot: &'static [(&'static str, f32)],
    pub genes: &'static [(usize, &'static str)],
}

impl Species {
    pub fn secret(&self) -> bool {
        self.rarity < 0.8
    }

    pub fn complexity(&self) -> i32 {
        (1.35 / self.rarity * 1.5) as i32
    }
}

pub fn species(uid: &str) -> &'static Species {
    let known = SPECIES.iter().find(|species| species.uid == uid);
    known.unwrap_or(&SPECIES[0])
}

const SIZES: &[(&str, f32)] = &[
    ("sizeSmallest", 0.3),
    ("sizeSmaller", 0.4),
    ("sizeSmall", 0.5),
    ("sizeAverage", 0.6),
    ("sizeLarge", 0.75),
    ("sizeLarger", 0.9),
    ("sizeLargest", 1.0),
];

/// The alleles only butterflies have. `trees::allele` reads this, so it must not look any up.
pub fn alleles() -> Vec<Allele> {
    let sizes = SIZES
        .iter()
        .map(|&(uid, value)| (uid, false, Value::Float(value)));
    let named = SPECIES
        .iter()
        .map(|species| (species.uid, species.dominant))
        .chain([("butterflyNone", false)])
        .map(|(uid, dominant)| (uid, dominant, Value::Name(uid)));
    let all = sizes.chain(named);
    all.map(|(uid, dominant, value)| Allele {
        uid,
        dominant,
        value,
    })
    .collect()
}

/// The plainest butterfly's genes (`ButterflyBranchDefinition.getTemplate`).
const PLAIN: [&str; slot::COUNT] = [
    "mothBrimstone",
    "sizeSmall",
    "speedSlowest",
    "lifespanShorter",
    "i3d",
    "i3d",
    "toleranceNone",
    "toleranceNone",
    "boolFalse",
    "boolFalse",
    "boolFalse",
    "flowersVanilla",
    "butterflyNone",
    "territoryAverage",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButterflyKind;

impl Kind for ButterflyKind {
    fn template(uid: &str) -> Vec<&'static Allele> {
        let species = species(uid);
        let mut genes = PLAIN;
        genes[slot::SPECIES] = species.uid;
        for (slot, gene) in species.genes {
            genes[*slot] = gene;
        }
        genes.iter().filter_map(|uid| allele(uid)).collect()
    }
}

pub type Genes = Genome<ButterflyKind>;

/// One butterfly, caterpillar or serum.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Butterfly {
    pub genome: Saved<ButterflyKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mate: Option<Saved<ButterflyKind>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub analyzed: bool,
}

impl Butterfly {
    pub fn new(genome: Genes) -> Self {
        Self {
            genome: Saved(genome),
            mate: None,
            analyzed: false,
        }
    }

    pub fn of(uid: &str) -> Self {
        Self::new(Genes::of(uid))
    }

    pub fn genes(&self) -> &Genes {
        &self.genome.0
    }

    pub fn species(&self) -> &'static Species {
        species(self.genes().name(slot::SPECIES))
    }

    pub fn hidden_species(&self) -> &'static Species {
        species(name_of(self.genes().inactive(slot::SPECIES)))
    }

    /// The nocturnal gene flies day and night, else it keeps its species' hours.
    pub fn is_active(&self, day: bool) -> bool {
        self.genes().flag(slot::NOCTURNAL) || day != self.species().nocturnal
    }

    pub fn can_fly(&self, day: bool, raining: bool) -> bool {
        (!raining || self.genes().flag(slot::TOLERANT_FLYER)) && self.is_active(day)
    }

    /// Whether it bears the climate there.
    pub fn stands(&self, temperature: Temperature, humidity: Humidity) -> bool {
        let species = self.species();
        let heat = self.genes().tolerance(slot::HEAT_TOLERANCE);
        let wet = self.genes().tolerance(slot::WET_TOLERANCE);
        climate::stands_heat(temperature, species.temperature, heat)
            && climate::stands_wet(humidity, species.humidity, wet)
    }

    pub fn can_take_flight(
        &self,
        day: bool,
        raining: bool,
        temperature: Temperature,
        humidity: Humidity,
    ) -> bool {
        self.can_fly(day, raining) && self.stands(temperature, humidity)
    }

    pub fn can_spawn(
        &self,
        biome: &str,
        day: bool,
        raining: bool,
        temperature: Temperature,
        humidity: Humidity,
    ) -> bool {
        let biomes = self.species().biomes;
        (biomes.is_empty() || biomes.iter().any(|land| land.holds(biome)))
            && self.can_take_flight(day, raining, temperature, humidity)
    }

    /// The child it lays in a leaf, if it has mated. No butterfly mutation is registered.
    pub fn caterpillar(&self, rng: &mut XorShift64) -> Option<Self> {
        let Saved(mate) = self.mate.as_ref()?;
        Some(Self::new(Genes::mix(rng, self.genes(), mate)))
    }

    pub fn loot(&self, rng: &mut XorShift64) -> Vec<&'static str> {
        self.roll(rng, self.species().loot)
    }

    pub fn caterpillar_loot(&self, rng: &mut XorShift64) -> Vec<&'static str> {
        self.roll(rng, self.species().caterpillar_loot)
    }

    fn roll(&self, rng: &mut XorShift64, table: &[(&'static str, f32)]) -> Vec<&'static str> {
        let metabolism = self.metabolism() as f32 / 10.0;
        let hits = table
            .iter()
            .filter(|(_, chance)| unit(rng) < chance * metabolism);
        hits.map(|&(item, _)| item).collect()
    }

    /// Leaf ticks until its caterpillar is grown (`TileLeaves.matureCaterpillar`).
    pub fn matures_after(&self) -> i32 {
        let lifespan = self.genes().int(slot::LIFESPAN) as f32;
        (lifespan / (self.fertility() * 2) as f32).round() as i32
    }

    pub fn metabolism(&self) -> i32 {
        self.genes().int(slot::METABOLISM)
    }

    pub fn fertility(&self) -> i32 {
        self.genes().int(slot::FERTILITY)
    }

    pub fn size(&self) -> f32 {
        self.genes().float(slot::SIZE)
    }

    pub fn speed(&self) -> f32 {
        self.genes().float(slot::SPEED)
    }
}

/// The butterfly a random leaf tick brings out (`ButterflySpawner`); the caller checks the count, the climate
/// and the place.
pub fn spawn(rng: &mut XorShift64, sappiness: f32, tree_yield: f32) -> Option<Butterfly> {
    if unit(rng) >= sappiness * tree_yield {
        return None;
    }
    let species = &SPECIES[below(rng, SPECIES.len() as i32) as usize];
    (unit(rng) < species.rarity * 0.5).then(|| Butterfly::of(species.uid))
}
