pub mod climate;

use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tolerance {
    pub down: u8,
    pub up: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Float(f32),
    Int(i32),
    Area([i32; 3]),
    Tolerance(Tolerance),
    Bool(bool),

    Name(&'static str),
}

#[derive(Debug, PartialEq)]
pub struct Allele {
    pub uid: &'static str,
    pub dominant: bool,
    pub value: Value,
}

const fn a(uid: &'static str, dominant: bool, value: Value) -> Allele {
    Allele {
        uid,
        dominant,
        value,
    }
}

const fn t(uid: &'static str, dominant: bool, down: u8, up: u8) -> Allele {
    a(uid, dominant, Value::Tolerance(Tolerance { down, up }))
}

pub static SHARED: &[Allele] = &[
    a("speedSlowest", true, Value::Float(0.3)),
    a("speedSlower", true, Value::Float(0.6)),
    a("speedSlow", true, Value::Float(0.8)),
    a("speedNormal", false, Value::Float(1.0)),
    a("speedFast", true, Value::Float(1.2)),
    a("speedFaster", false, Value::Float(1.4)),
    a("speedFastest", false, Value::Float(1.7)),
    a("lifespanShortest", false, Value::Int(10)),
    a("lifespanShorter", true, Value::Int(20)),
    a("lifespanShort", true, Value::Int(30)),
    a("lifespanShortened", true, Value::Int(35)),
    a("lifespanNormal", false, Value::Int(40)),
    a("lifespanElongated", true, Value::Int(45)),
    a("lifespanLong", false, Value::Int(50)),
    a("lifespanLonger", false, Value::Int(60)),
    a("lifespanLongest", false, Value::Int(70)),
    a("fertilityLow", true, Value::Int(1)),
    a("fertilityNormal", true, Value::Int(2)),
    a("fertilityHigh", false, Value::Int(3)),
    a("fertilityMaximum", false, Value::Int(4)),
    a("floweringSlowest", true, Value::Int(5)),
    a("floweringSlower", false, Value::Int(10)),
    a("floweringSlow", false, Value::Int(15)),
    a("floweringAverage", false, Value::Int(20)),
    a("floweringFast", false, Value::Int(25)),
    a("floweringFaster", false, Value::Int(30)),
    a("floweringFastest", false, Value::Int(35)),
    a("floweringMaximum", true, Value::Int(99)),
    a("territoryAverage", false, Value::Area([9, 6, 9])),
    a("territoryLarge", false, Value::Area([11, 8, 11])),
    a("territoryLarger", false, Value::Area([13, 12, 13])),
    a("territoryLargest", false, Value::Area([15, 13, 15])),
    t("toleranceNone", false, 0, 0),
    t("toleranceBoth1", true, 1, 1),
    t("toleranceBoth2", false, 2, 2),
    t("toleranceBoth3", false, 3, 3),
    t("toleranceBoth4", false, 4, 4),
    t("toleranceBoth5", false, 5, 5),
    t("toleranceUp1", true, 0, 1),
    t("toleranceUp2", false, 0, 2),
    t("toleranceUp3", false, 0, 3),
    t("toleranceUp4", false, 0, 4),
    t("toleranceUp5", false, 0, 5),
    t("toleranceDown1", true, 1, 0),
    t("toleranceDown2", false, 2, 0),
    t("toleranceDown3", false, 3, 0),
    t("toleranceDown4", false, 4, 0),
    t("toleranceDown5", false, 5, 0),
    a("boolTrue", false, Value::Bool(true)),
    a("boolFalse", false, Value::Bool(false)),
];

static ALLELES: LazyLock<HashMap<&'static str, &'static Allele>> = LazyLock::new(|| {
    let own = crate::bees::alleles().leak();
    let all = SHARED.iter().chain(own.iter());
    all.map(|allele| (allele.uid, allele)).collect()
});

pub fn allele(uid: &str) -> Option<&'static Allele> {
    ALLELES.get(uid).copied()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chromosome {
    pub primary: &'static Allele,
    pub secondary: &'static Allele,
}

impl Chromosome {
    pub fn pure(allele: &'static Allele) -> Self {
        Self {
            primary: allele,
            secondary: allele,
        }
    }

    pub fn active(&self) -> &'static Allele {
        if !self.primary.dominant && self.secondary.dominant {
            self.secondary
        } else {
            self.primary
        }
    }

    pub fn inactive(&self) -> &'static Allele {
        if std::ptr::eq(self.active(), self.primary) {
            self.secondary
        } else {
            self.primary
        }
    }

    pub fn inherit(rng: &mut XorShift64, one: &Self, two: &Self) -> Self {
        let mut pick = |from: &Self| {
            if coin(rng) {
                from.primary
            } else {
                from.secondary
            }
        };
        let (first, second) = (pick(one), pick(two));
        let (primary, secondary) = if coin(rng) {
            (first, second)
        } else {
            (second, first)
        };
        Self { primary, secondary }
    }
}

pub trait Kind: Copy + 'static {
    fn template(species: &str) -> Vec<&'static Allele>;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<String>", into = "Vec<String>")]
pub struct Genome<K: Kind> {
    pub slots: Vec<Chromosome>,
    kind: std::marker::PhantomData<K>,
}

impl<K: Kind> Genome<K> {
    pub fn new(slots: Vec<Chromosome>) -> Self {
        Self {
            slots,
            kind: std::marker::PhantomData,
        }
    }

    pub fn of(species: &str) -> Self {
        Self::new(
            K::template(species)
                .into_iter()
                .map(Chromosome::pure)
                .collect(),
        )
    }

    pub fn active(&self, slot: usize) -> &'static Allele {
        self.slots[slot].active()
    }

    pub fn inactive(&self, slot: usize) -> &'static Allele {
        self.slots[slot].inactive()
    }

    pub fn set(&mut self, slot: usize, uid: &str) {
        if let Some(allele) = allele(uid) {
            self.slots[slot] = Chromosome::pure(allele);
        }
    }

    pub fn name(&self, slot: usize) -> &'static str {
        name_of(self.active(slot))
    }

    pub fn int(&self, slot: usize) -> i32 {
        match self.active(slot).value {
            Value::Int(value) => value,
            _ => 0,
        }
    }

    pub fn float(&self, slot: usize) -> f32 {
        match self.active(slot).value {
            Value::Float(value) => value,
            _ => 0.0,
        }
    }

    pub fn flag(&self, slot: usize) -> bool {
        self.active(slot).value == Value::Bool(true)
    }

    pub fn area(&self, slot: usize) -> [i32; 3] {
        match self.active(slot).value {
            Value::Area(value) => value,
            _ => [1; 3],
        }
    }

    pub fn tolerance(&self, slot: usize) -> Tolerance {
        match self.active(slot).value {
            Value::Tolerance(value) => value,
            _ => Tolerance::default(),
        }
    }

    pub fn mix(rng: &mut XorShift64, one: &Self, two: &Self) -> Self {
        let pairs = one.slots.iter().zip(&two.slots);
        Self::new(pairs.map(|(a, b)| Chromosome::inherit(rng, a, b)).collect())
    }
}

pub fn name_of(allele: &'static Allele) -> &'static str {
    match allele.value {
        Value::Name(name) => name,
        _ => allele.uid,
    }
}

impl<K: Kind> From<Genome<K>> for Vec<String> {
    fn from(genome: Genome<K>) -> Self {
        let text = |c: &Chromosome| {
            if c.primary == c.secondary {
                c.primary.uid.to_string()
            } else {
                format!("{} {}", c.primary.uid, c.secondary.uid)
            }
        };
        genome.slots.iter().map(text).collect()
    }
}

impl<K: Kind> From<Vec<String>> for Genome<K> {
    fn from(saved: Vec<String>) -> Self {
        let read = |text: &String| {
            let mut both = text.split(' ').map(allele);
            let primary = both.next().flatten()?;
            let secondary = both.next().unwrap_or(Some(primary))?;
            Some(Chromosome { primary, secondary })
        };
        let species = saved.first().and_then(read);
        let species = species.map_or("", |pair| name_of(pair.active()));
        let mut genome = Self::of(species);
        for (slot, own) in genome.slots.iter_mut().enumerate() {
            if let Some(pair) = saved.get(slot).and_then(read)
                && std::mem::discriminant(&pair.primary.value)
                    == std::mem::discriminant(&own.primary.value)
                && std::mem::discriminant(&pair.secondary.value)
                    == std::mem::discriminant(&own.primary.value)
            {
                *own = pair;
            }
        }
        genome
    }
}

pub fn coin(rng: &mut XorShift64) -> bool {
    rng.next_u64() >> 63 == 1
}

pub fn unit(rng: &mut XorShift64) -> f32 {
    (rng.next_u64() >> 40) as f32 / (1u32 << 24) as f32
}

pub fn below(rng: &mut XorShift64, n: i32) -> i32 {
    ((rng.next_u64() >> 33) % n.max(1) as u64) as i32
}
