//! Trees: their genes, how a sapling grows, what a leaf ripens and drops, and how two trees cross
//! (`forestry.arboriculture`).

pub mod shapes;
pub mod species;

use crate::butterflies::Butterfly;
use crate::genetics::climate::{Humidity, Temperature};
use crate::genetics::{Allele, Genome, Kind, Value, below, coin, name_of, unit};
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

pub use species::{MUTATIONS, SPECIES};

/// `EnumTreeChromosome`, in order.
pub mod slot {
    pub const SPECIES: usize = 0;
    pub const GROWTH: usize = 1;
    pub const HEIGHT: usize = 2;
    pub const FERTILITY: usize = 3;
    pub const FRUITS: usize = 4;
    pub const YIELD: usize = 5;
    pub const PLANT: usize = 6;
    pub const SAPPINESS: usize = 7;
    pub const TERRITORY: usize = 8;
    pub const EFFECT: usize = 9;
    pub const MATURATION: usize = 10;
    pub const GIRTH: usize = 11;
    pub const FIREPROOF: usize = 12;
    pub const COUNT: usize = 13;
}

/// Which of the six leaf pictures (`EnumLeafType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foliage {
    Deciduous,
    Conifers,
    Jungle,
    Willow,
    Maple,
    Palm,
}

/// `EnumFruitFamily`: a species only bears fruit of its own families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Pomes,
    Nux,
    Prunes,
    Jungle,
}

#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub uid: &'static str,
    pub name: &'static str,
    pub binomial: &'static str,
    /// Its genus, as the analyzer prints it.
    pub branch: &'static str,
    pub dominant: bool,
    pub foliage: Foliage,
    pub colour: u32,
    /// Of a pollinated leaf, to one who wears the spectacles.
    pub mated: u32,
    pub log: &'static str,
    pub fireproof_log: &'static str,
    pub families: &'static [Family],
    pub genes: &'static [(usize, &'static str)],
}

#[derive(Clone, Copy, Debug)]
pub struct Mutation {
    pub result: &'static str,
    pub parents: [&'static str; 2],
    pub chance: f32,
    pub heat: Option<(Temperature, Temperature)>,
    pub wet: Option<(Humidity, Humidity)>,
}

/// How a fruit grows (`IFruitProvider`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Growth {
    /// In the leaves, as ripe the first day as the last.
    Random { colour: u32 },
    /// In the leaves, from the callow to the ripe colour.
    Ripening { ripe: u32, callow: u32 },
    /// A block on the trunk.
    Pod { block: &'static str },
}

#[derive(Clone, Copy, Debug)]
pub struct Fruit {
    pub uid: &'static str,
    pub dominant: bool,
    pub family: Family,
    pub growth: Growth,
    /// Steps until it is ripe.
    pub period: u32,
    /// The picture over the leaves.
    pub overlay: &'static str,
    pub item: &'static str,
    pub count: u32,
}

const fn ripening(
    uid: &'static str,
    family: Family,
    overlay: &'static str,
    item: &'static str,
    period: u32,
    [ripe, callow]: [u32; 2],
) -> Fruit {
    Fruit {
        uid,
        dominant: true,
        family,
        growth: Growth::Ripening { ripe, callow },
        period,
        overlay,
        item,
        count: 1,
    }
}

const fn pod(uid: &'static str, block: &'static str, item: &'static str, count: u32) -> Fruit {
    Fruit {
        uid,
        dominant: false,
        family: Family::Jungle,
        growth: Growth::Pod { block },
        period: 2,
        overlay: "",
        item,
        count,
    }
}

/// `AlleleFruit`, without "none".
pub static FRUITS: &[Fruit] = &[
    Fruit {
        uid: "fruitApple",
        dominant: false,
        family: Family::Pomes,
        growth: Growth::Random { colour: 16_723_502 },
        period: 10,
        overlay: "pomes",
        item: "minecraft:apple",
        count: 1,
    },
    pod("fruitCocoa", "minecraft:cocoa", "minecraft:cocoa_beans", 1),
    ripening(
        "fruitChestnut",
        Family::Nux,
        "nuts",
        "forestry:fruit_chestnut",
        6,
        [8_336_189, 12_898_890],
    ),
    ripening(
        "fruitWalnut",
        Family::Nux,
        "nuts",
        "forestry:fruit_walnut",
        8,
        [16_491_080, 12_898_890],
    ),
    ripening(
        "fruitCherry",
        Family::Prunes,
        "berries",
        "forestry:fruit_cherry",
        10,
        [16_723_502, 12_898_890],
    ),
    pod(
        "fruitDates",
        "forestry:fruit_pod",
        "forestry:fruit_dates",
        4,
    ),
    pod(
        "fruitPapaya",
        "forestry:fruit_pod",
        "forestry:fruit_papaya",
        1,
    ),
    ripening(
        "fruitLemon",
        Family::Prunes,
        "citrus",
        "forestry:fruit_lemon",
        10,
        [15_658_496, 10_092_288],
    ),
    ripening(
        "fruitPlum",
        Family::Prunes,
        "plums",
        "forestry:fruit_plum",
        10,
        [6_698_054, 15_662_874],
    ),
];

/// The plainest tree's genes (`TreeBranchDefinition.getTemplate`).
const PLAIN: [&str; slot::COUNT] = [
    "treeOak",
    "growthLightlevel",
    "heightSmall",
    "saplingsLower",
    "fruitNone",
    "yieldLowest",
    "plantTypeNone",
    "sappinessLowest",
    "territoryAverage",
    "leavesNone",
    "maturationAverage",
    "i1d",
    "boolFalse",
];

const FLOATS: &[(&str, bool, f32)] = &[
    ("heightSmallest", false, 0.25),
    ("heightSmaller", false, 0.5),
    ("heightSmall", false, 0.75),
    ("heightAverage", false, 1.0),
    ("heightLarge", false, 1.25),
    ("heightLarger", false, 1.5),
    ("heightLargest", false, 1.75),
    ("heightGigantic", false, 2.0),
    ("saplingsLowest", true, 0.01),
    ("saplingsLower", true, 0.025),
    ("saplingsLow", true, 0.035),
    ("saplingsAverage", true, 0.05),
    ("saplingsHigh", true, 0.1),
    ("saplingsHigher", true, 0.2),
    ("saplingsHighest", true, 0.3),
    ("yieldLowest", true, 0.025),
    ("yieldLower", true, 0.05),
    ("yieldLow", true, 0.1),
    ("yieldAverage", true, 0.2),
    ("yieldHigh", false, 0.3),
    ("yieldHigher", false, 0.35),
    ("yieldHighest", false, 0.4),
    ("sappinessLowest", true, 0.1),
    ("sappinessLower", true, 0.2),
    ("sappinessLow", true, 0.3),
    ("sappinessAverage", true, 0.4),
    ("sappinessHigh", true, 0.6),
    ("sappinessHigher", false, 0.8),
    ("sappinessHighest", false, 1.0),
];

/// How long to maturity, and the counted genes: a trunk's girth, a butterfly's metabolism and brood.
const COUNTS: &[(&str, bool, i32)] = &[
    ("maturationSlowest", true, 10),
    ("maturationSlower", false, 7),
    ("maturationSlow", true, 5),
    ("maturationAverage", false, 4),
    ("maturationFast", false, 3),
    ("maturationFaster", false, 2),
    ("maturationFastest", false, 1),
    ("i1d", true, 1),
    ("i2d", true, 2),
    ("i3d", true, 3),
    ("i4d", true, 4),
    ("i5d", true, 5),
    ("i6d", true, 6),
    ("i7d", true, 7),
    ("i8d", true, 8),
    ("i9d", true, 9),
    ("i10d", true, 10),
];

const NAMES: &[(&str, bool)] = &[
    ("growthLightlevel", false),
    ("growthAcacia", false),
    ("growthTropical", false),
    ("fruitNone", false),
    ("leavesNone", false),
    ("plantTypeNone", true),
    ("plantTypePlains", false),
    ("plantTypeDesert", false),
];

/// The alleles only trees have, and the counted ones they share with butterflies.
pub fn alleles() -> Vec<Allele> {
    let floats = FLOATS
        .iter()
        .map(|&(uid, dominant, value)| (uid, dominant, Value::Float(value)));
    let counts = COUNTS
        .iter()
        .map(|&(uid, dominant, value)| (uid, dominant, Value::Int(value)));
    let named = SPECIES
        .iter()
        .map(|species| (species.uid, species.dominant))
        .chain(FRUITS.iter().map(|fruit| (fruit.uid, fruit.dominant)))
        .chain(NAMES.iter().copied())
        .map(|(uid, dominant)| (uid, dominant, Value::Name(uid)));
    let all = floats.chain(counts).chain(named);
    all.map(|(uid, dominant, value)| Allele {
        uid,
        dominant,
        value,
    })
    .collect()
}

/// shortcut: `genetics::allele` only knows the bees' table; once it chains `trees::alleles()` and
/// `butterflies::alleles()` this, `Genes` and `genes` below go and `Genome` is saved as it is.
static OWN: LazyLock<HashMap<&'static str, &'static Allele>> = LazyLock::new(|| {
    let mut all = alleles();
    all.extend(crate::butterflies::alleles());
    all.leak()
        .iter()
        .map(|allele| (allele.uid, allele))
        .collect()
});

pub fn allele(uid: &str) -> Option<&'static Allele> {
    OWN.get(uid)
        .copied()
        .or_else(|| crate::genetics::allele(uid))
}

/// A genome as it is saved, read back with every kind's alleles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<String>", into = "Vec<String>")]
pub struct Saved<K: Kind>(pub Genome<K>);

impl<K: Kind> From<Saved<K>> for Vec<String> {
    fn from(saved: Saved<K>) -> Self {
        saved.0.into()
    }
}

/// A slot that is missing or holds no known allele is as the species has it.
impl<K: Kind> From<Vec<String>> for Saved<K> {
    fn from(saved: Vec<String>) -> Self {
        let read = |text: &String| {
            let mut both = text.split(' ').map(allele);
            let primary = both.next().flatten()?;
            let secondary = both.next().unwrap_or(Some(primary))?;
            Some(crate::genetics::Chromosome { primary, secondary })
        };
        let first = saved.first().and_then(read);
        let mut genome = Genome::of(first.map_or("", |pair| name_of(pair.active())));
        let sort = |allele: &Allele| std::mem::discriminant(&allele.value);
        for (slot, own) in genome.slots.iter_mut().enumerate() {
            if let Some(pair) = saved.get(slot).and_then(read)
                && sort(pair.primary) == sort(own.primary)
                && sort(pair.secondary) == sort(own.primary)
            {
                *own = pair;
            }
        }
        Self(genome)
    }
}

pub fn species(uid: &str) -> &'static Species {
    let known = SPECIES.iter().find(|species| species.uid == uid);
    known.unwrap_or(&SPECIES[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeKind;

impl Kind for TreeKind {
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

pub type Genes = Genome<TreeKind>;

/// Where a tree stands, as far as its growth asks.
pub trait Ground {
    /// Air, or a block a tree grows through.
    fn is_open(&self, at: [i32; 3]) -> bool;
    fn light(&self, at: [i32; 3]) -> i32;
    /// The biome's temperature and rainfall.
    fn climate(&self) -> (f32, f32);
    /// The species of the sapling there.
    fn sapling(&self, at: [i32; 3]) -> Option<&'static str>;
}

/// One tree: a sapling's, a leaf's, a pollen grain's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub genome: Saved<TreeKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mate: Option<Saved<TreeKind>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub analyzed: bool,
}

impl Tree {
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

    /// Its fruit, if its species can bear it.
    pub fn fruit(&self) -> Option<&'static Fruit> {
        let uid = self.genes().name(slot::FRUITS);
        let fruit = FRUITS.iter().find(|fruit| fruit.uid == uid)?;
        self.species()
            .families
            .contains(&fruit.family)
            .then_some(fruit)
    }

    /// The fruit in its leaves.
    pub fn leaf_fruit(&self) -> Option<&'static Fruit> {
        self.fruit()
            .filter(|fruit| !matches!(fruit.growth, Growth::Pod { .. }))
    }

    /// The block of its fruit on the trunk.
    pub fn pod(&self) -> Option<&'static Fruit> {
        self.fruit()
            .filter(|fruit| matches!(fruit.growth, Growth::Pod { .. }))
    }

    pub fn log(&self) -> &'static str {
        let species = self.species();
        if self.genes().flag(slot::FIREPROOF) {
            species.fireproof_log
        } else {
            species.log
        }
    }

    /// Damage a leaf stands before it dies.
    pub fn resilience(&self) -> i32 {
        let base = self.genes().float(slot::FERTILITY) * self.genes().float(slot::SAPPINESS);
        ((base * 100.0) as i32).max(1) * 10
    }

    pub fn maturity(&self) -> i32 {
        self.genes().int(slot::MATURATION)
    }

    pub fn girth(&self) -> i32 {
        self.genes().int(slot::GIRTH).max(1)
    }

    /// Whether the desert's ground holds it too.
    pub fn likes_sand(&self) -> bool {
        self.genes().name(slot::PLANT) == "plantTypeDesert"
    }

    pub fn sappy(&self, rng: &mut XorShift64) -> bool {
        unit(rng) < self.genes().float(slot::SAPPINESS)
    }

    /// Room, light and climate, and a full square of its own kind (`GrowthProvider.canGrow`). `at` is the
    /// north-west sapling.
    pub fn can_grow(&self, ground: &dyn Ground, [x, y, z]: [i32; 3], height: i32) -> bool {
        let girth = self.girth();
        let off = (girth - 1) / 2;
        let mut room = (x - off..x + girth - 2 * off)
            .flat_map(|x| (z + off..z + girth).map(move |z| (x, z)))
            .flat_map(|(x, z)| (y + 1..y + height + 2).map(move |y| [x, y, z]));
        let side = -off..girth - off;
        let mut square = side
            .clone()
            .flat_map(|dx| side.clone().map(move |dz| [x + dx, y, z + dz]));
        let own = self.species().uid;
        room.all(|at| ground.is_open(at))
            && ground.light([x, y + 1, z]) > 6
            && self.stands(ground)
            && (girth == 1 || square.all(|at| ground.sapling(at) == Some(own)))
    }

    /// A tropical one wants the jungle's rain and a heat between the jungle's and the desert's.
    fn stands(&self, ground: &dyn Ground) -> bool {
        let (heat, rain) = ground.climate();
        self.genes().name(slot::GROWTH) != "growthTropical"
            || ((0.9..=2.0).contains(&rain) && (0.95..=1.9).contains(&heat))
    }

    /// Its own children: itself again, or a cross if it was pollinated.
    pub fn saplings(
        &self,
        rng: &mut XorShift64,
        climate: (Temperature, Humidity),
        researched: &dyn Fn(&Mutation) -> bool,
        modifier: f32,
    ) -> Option<Self> {
        if unit(rng) > self.genes().float(slot::FERTILITY) * modifier {
            return None;
        }
        let Some(Saved(mate)) = &self.mate else {
            return Some(Self::new(self.genes().clone()));
        };
        let own = self.genes();
        let new = mutated(own, mate, rng, climate, researched)
            .or_else(|| mutated(mate, own, rng, climate, researched));
        Some(Self::new(new.unwrap_or_else(|| Genes::mix(rng, own, mate))))
    }

    /// Whether this leaf takes that pollen.
    pub fn takes(&self, pollen: &Self) -> bool {
        self.mate.is_none() && self.genome != pollen.genome
    }

    /// What its fruit gives after `ripe` steps, as (item, count).
    pub fn harvest(&self, rng: &mut XorShift64, ripe: u32) -> Option<(&'static str, u32)> {
        let fruit = self.leaf_fruit()?;
        let own = self.genes().float(slot::YIELD);
        let chance = if let Growth::Random { .. } = fruit.growth {
            own
        } else {
            let stage = ripe.min(fruit.period) as f32 / fruit.period as f32;
            if stage < 0.5 {
                return None;
            }
            own * 5.0 * stage
        };
        (unit(rng) <= chance).then_some((fruit.item, fruit.count))
    }
}

/// What a leaf keeps (`TileLeaves`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    pub tree: Tree,
    /// Steps its fruit has ripened.
    #[serde(default)]
    pub ripe: u32,
    #[serde(default)]
    pub damage: i32,
    /// Put there by a player: it only has its species' looks.
    #[serde(default)]
    pub plain: bool,
    /// A log near it came or went: it falls if none holds it.
    #[serde(default)]
    pub loose: bool,
    #[serde(default)]
    pub caterpillar: Option<Butterfly>,
    #[serde(default)]
    pub matured: i32,
}

/// How a leaf shows itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Usual,
    Mated,
    Dead,
    Nursing,
}

impl Leaf {
    pub fn new(tree: Tree) -> Self {
        Self {
            tree,
            ripe: 0,
            damage: 0,
            plain: false,
            loose: false,
            caterpillar: None,
            matured: 0,
        }
    }

    pub fn is_dead(&self) -> bool {
        self.damage > self.tree.resilience()
    }

    pub fn fruit(&self) -> Option<&'static Fruit> {
        self.tree
            .leaf_fruit()
            .filter(|_| !self.plain && !self.is_dead())
    }

    pub fn look(&self) -> Look {
        if self.is_dead() {
            Look::Dead
        } else if self.caterpillar.is_some() {
            Look::Nursing
        } else if self.tree.mate.is_some() {
            Look::Mated
        } else {
            Look::Usual
        }
    }

    /// The fruit it shows and how far it is, 1 (callow) to 4 (ripe). An oak hides its apples.
    pub fn shows(&self) -> Option<(&'static Fruit, u32)> {
        let fruit = self.fruit()?;
        let hidden = fruit.uid == "fruitApple" && self.tree.species().uid == "treeOak";
        let step = match fruit.growth {
            Growth::Random { .. } => 1,
            _ => 1 + self.ripe.min(fruit.period) * 3 / fruit.period,
        };
        (!hidden).then_some((fruit, step))
    }

    pub fn is_ripe(&self) -> bool {
        self.fruit().is_none_or(|fruit| self.ripe >= fruit.period)
    }

    pub fn takes(&self, pollen: &Tree) -> bool {
        !self.plain && self.tree.takes(pollen)
    }

    /// Its fruit, which starts anew.
    pub fn pick(&mut self, rng: &mut XorShift64) -> Option<(&'static str, u32)> {
        self.fruit()?;
        let got = self.tree.harvest(rng, self.ripe);
        self.ripe = 0;
        got
    }

    /// `onBlockTick`: heals, ripens, feeds its caterpillar; gives the butterfly that is ready to fly.
    pub fn tick(
        &mut self,
        rng: &mut XorShift64,
        flies: impl Fn(&Butterfly) -> bool,
    ) -> Option<Butterfly> {
        if self.plain {
            return None;
        }
        if !self.is_dead() && self.damage > 0 {
            self.damage -= 1;
        }
        if !self.is_ripe() && self.tree.sappy(rng) {
            self.ripe += 1;
        }
        let guest = self.caterpillar.as_ref()?;
        self.matured += 1;
        self.damage += guest.metabolism();
        (self.matured >= guest.matures_after() && flies(guest)).then(|| guest.clone())
    }
}

/// What a planted sapling keeps (`TileSapling`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sprout {
    pub tree: Tree,
    #[serde(default)]
    pub ticks: i32,
}

/// What a fruit on a trunk keeps (`TileFruitPod`); its stage is the block's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hanging {
    pub fruit: String,
    pub sappiness: f32,
}

impl Hanging {
    /// What it drops at this stage.
    pub fn harvest(&self, stage: u32) -> Option<(&'static str, u32)> {
        let fruit = fruit(&self.fruit)?;
        (stage >= 2).then_some((fruit.item, fruit.count))
    }
}

pub fn fruit(uid: &str) -> Option<&'static Fruit> {
    FRUITS.iter().find(|fruit| fruit.uid == uid)
}

/// The kinds of tree a leaf or sapling of the game itself is (`registerErsatzGenomes`).
pub fn of_vanilla(block: &str) -> Option<&'static str> {
    let wood = block.strip_prefix("minecraft:")?;
    let wood = wood
        .strip_suffix("_leaves")
        .or_else(|| wood.strip_suffix("_sapling"))?;
    Some(match wood {
        "oak" => "treeOak",
        "spruce" => "treeSpruce",
        "birch" => "treeBirch",
        "jungle" => "treeJungle",
        "acacia" => "treeAcaciaVanilla",
        "dark_oak" => "treeDarkOak",
        _ => return None,
    })
}

impl Fruit {
    /// Its colour in the leaves after `ripe` steps.
    pub fn colour(&self, ripe: u32) -> u32 {
        match self.growth {
            Growth::Random { colour } => colour,
            Growth::Ripening { ripe: full, callow } => {
                let stage = ripe.min(self.period) as f32 / self.period as f32;
                [16, 8, 0].iter().fold(0, |sum, shift| {
                    let part = |colour: u32| (colour >> shift & 255) as f32;
                    let mixed = part(callow) + (part(full) - part(callow)) * stage;
                    sum | (mixed as u32) << shift
                })
            }
            Growth::Pod { .. } => 0xFF_FFFF,
        }
    }
}

impl Mutation {
    pub fn key(&self) -> String {
        format!("{}-{}={}", self.parents[0], self.parents[1], self.result)
    }

    fn holds(&self, (heat, wet): (Temperature, Humidity)) -> bool {
        self.heat
            .is_none_or(|(low, high)| (low..=high).contains(&heat))
            && self
                .wet
                .is_none_or(|(low, high)| (low..=high).contains(&wet))
    }
}

/// The genes of a new species, if the parents' species give one here (`Tree.mutateSpecies`).
fn mutated(
    one: &Genes,
    two: &Genes,
    rng: &mut XorShift64,
    climate: (Temperature, Humidity),
    researched: &dyn Fn(&Mutation) -> bool,
) -> Option<Genes> {
    let (first, second) = if coin(rng) { (one, two) } else { (two, one) };
    let pair = [
        name_of(first.slots[slot::SPECIES].primary),
        name_of(second.slots[slot::SPECIES].secondary),
    ];
    let fits = |m: &&Mutation| m.parents == pair || m.parents == [pair[1], pair[0]];
    let mut candidates: Vec<_> = MUTATIONS.iter().filter(fits).collect();
    for at in (1..candidates.len()).rev() {
        candidates.swap(at, below(rng, at as i32 + 1) as usize);
    }
    let hit = candidates.into_iter().find(|mutation| {
        // A researched one comes half as often again, by five percent at most.
        let more = if researched(mutation) {
            (mutation.chance * 0.5).min(5.0)
        } else {
            0.0
        };
        mutation.holds(climate) && mutation.chance + more > unit(rng) * 100.0
    })?;
    Some(Genes::of(hit.result))
}

impl Species {
    /// Its name among a block's states: "treeAcaciaVanilla" is "acacia_vanilla".
    pub fn state(&self) -> String {
        let mut name = String::new();
        for letter in self.uid.trim_start_matches("tree").chars() {
            if letter.is_uppercase() && !name.is_empty() {
                name.push('_');
            }
            name.push(letter.to_ascii_lowercase());
        }
        name
    }
}

pub fn of_state(name: &str) -> &'static Species {
    let known = SPECIES.iter().find(|species| species.state() == name);
    known.unwrap_or(&SPECIES[0])
}
