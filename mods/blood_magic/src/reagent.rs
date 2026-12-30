use std::collections::BTreeMap;

use rekkit_core::fluid::{FluidStack, FluidTank};
use serde::{Deserialize, Serialize};

pub const UNITS_PER_ITEM: u32 = 1000;

pub const TRANSFER_PER_TICK: u32 = 20;

pub const CONDUIT_TANK_CAPACITY: u32 = 2000;

pub const BELLJAR_CAPACITY: u32 = 16000;

pub const ALL: [Reagent; 15] = [
    Reagent::Sanctus,
    Reagent::Incendium,
    Reagent::Aquasalus,
    Reagent::Magicales,
    Reagent::Aether,
    Reagent::Crepitous,
    Reagent::Crystallos,
    Reagent::Terrae,
    Reagent::Tenebrae,
    Reagent::Offensa,
    Reagent::Praesidium,
    Reagent::OrbisTerrae,
    Reagent::Virtus,
    Reagent::Reductus,
    Reagent::Potentia,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reagent {
    Sanctus,
    Incendium,
    Aquasalus,
    Magicales,
    Aether,
    Crepitous,
    Crystallos,
    Terrae,
    Tenebrae,
    Offensa,
    Praesidium,
    OrbisTerrae,
    Virtus,
    Reductus,
    Potentia,
}

impl Reagent {
    pub fn id(self) -> &'static str {
        match self {
            Reagent::Sanctus => "sanctus",
            Reagent::Incendium => "incendium",
            Reagent::Aquasalus => "aquasalus",
            Reagent::Magicales => "magicales",
            Reagent::Aether => "aether",
            Reagent::Crepitous => "crepitous",
            Reagent::Crystallos => "crystallos",
            Reagent::Terrae => "terrae",
            Reagent::Tenebrae => "tenebrae",
            Reagent::Offensa => "offensa",
            Reagent::Praesidium => "praesidium",
            Reagent::OrbisTerrae => "orbisTerrae",
            Reagent::Virtus => "virtus",
            Reagent::Reductus => "reductus",
            Reagent::Potentia => "potentia",
        }
    }

    pub fn from_id(id: &str) -> Option<Reagent> {
        ALL.iter().copied().find(|r| r.id() == id)
    }

    pub fn colour(self) -> [u8; 3] {
        match self {
            Reagent::Sanctus => [255, 255, 0],
            Reagent::Incendium => [255, 0, 0],
            Reagent::Aquasalus => [0, 0, 255],
            Reagent::Magicales => [150, 0, 146],
            Reagent::Aether => [105, 223, 86],
            Reagent::Crepitous => [145, 145, 145],
            Reagent::Crystallos => [135, 255, 231],
            Reagent::Terrae => [147, 48, 13],
            Reagent::Tenebrae => [86, 86, 86],
            Reagent::Offensa => [126, 0, 0],
            Reagent::Praesidium => [135, 135, 135],
            Reagent::OrbisTerrae => [32, 94, 14],
            Reagent::Virtus => [180, 0, 0],
            Reagent::Reductus => [20, 93, 2],
            Reagent::Potentia => [64, 81, 208],
        }
    }
}

pub fn from_item(item: &str) -> Option<(Reagent, u32)> {
    let reagent = match item {
        "blood_magic:sanctus" => Reagent::Sanctus,
        "blood_magic:incendium" => Reagent::Incendium,
        "blood_magic:aquasalus" => Reagent::Aquasalus,
        "blood_magic:magicales" => Reagent::Magicales,
        "blood_magic:aether" => Reagent::Aether,
        "blood_magic:crepitous" => Reagent::Crepitous,
        "blood_magic:crystallos" => Reagent::Crystallos,
        "blood_magic:terrae" => Reagent::Terrae,
        "blood_magic:tenebrae" => Reagent::Tenebrae,
        "blood_magic:offensa" => Reagent::Offensa,
        "blood_magic:praesidium" => Reagent::Praesidium,
        "blood_magic:orbis_terrae" => Reagent::OrbisTerrae,
        "blood_magic:virtus" => Reagent::Virtus,
        "blood_magic:reductus" => Reagent::Reductus,
        "blood_magic:potentia" => Reagent::Potentia,
        _ => return None,
    };
    Some((reagent, UNITS_PER_ITEM))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReagentTank {
    tank: FluidTank,
}

impl ReagentTank {
    pub fn new(capacity: u32) -> Self {
        Self {
            tank: FluidTank::new(capacity),
        }
    }

    pub fn reagent(&self) -> Option<Reagent> {
        self.tank.fluid_id().and_then(Reagent::from_id)
    }

    pub fn amount(&self) -> u32 {
        self.tank.amount_mb()
    }

    pub fn capacity(&self) -> u32 {
        self.tank.capacity_mb
    }

    pub fn fill(&mut self, reagent: Reagent, amount: u32, simulate: bool) -> u32 {
        self.tank
            .fill(FluidStack::new(reagent.id(), amount), !simulate)
    }

    pub fn drain(&mut self, amount: u32, simulate: bool) -> Option<(Reagent, u32)> {
        let reagent = self.reagent()?;
        let out = self.tank.drain(amount, !simulate)?;
        Some((reagent, out.amount_mb))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segmented {
    pub tanks: Vec<ReagentTank>,

    pub tuned: BTreeMap<String, u32>,
}

impl Segmented {
    pub fn new(count: usize, capacity: u32) -> Self {
        Self {
            tanks: vec![ReagentTank::new(capacity); count],
            tuned: BTreeMap::new(),
        }
    }

    pub fn tuned_to(&self, reagent: Reagent) -> u32 {
        self.tuned.get(reagent.id()).copied().unwrap_or(0)
    }

    pub fn set_tuned(&mut self, reagent: Reagent, total: u32) {
        if total == 0 {
            self.tuned.remove(reagent.id());
        } else {
            self.tuned.insert(reagent.id().to_string(), total);
        }
    }

    pub fn held(&self) -> Vec<Reagent> {
        self.tanks.iter().filter_map(ReagentTank::reagent).collect()
    }

    pub fn colour(&self) -> u32 {
        let count = self.tanks.len().max(1) as u32;
        let mut sum = [0; 3];
        for reagent in self.held() {
            for (total, channel) in sum.iter_mut().zip(reagent.colour()) {
                *total += u32::from(channel);
            }
        }
        sum.iter()
            .fold(0, |rgb, total| (rgb << 8) | (total / count))
    }

    pub fn opacity(&self) -> u32 {
        self.tanks
            .first()
            .map_or(0, |tank| 200 * tank.amount() / tank.capacity().max(1))
    }

    pub fn fill(&mut self, reagent: Reagent, amount: u32, simulate: bool) -> u32 {
        let fillable = if self.tuned.is_empty() {
            self.tanks.len() as u32
        } else {
            self.tuned_to(reagent)
        };
        let mut total = 0;
        let mut filled = 0;
        for matching in [true, false] {
            for tank in self.tanks.iter_mut().rev() {
                let fits = if matching {
                    tank.reagent() == Some(reagent)
                } else {
                    tank.reagent().is_none()
                };
                if !fits {
                    continue;
                }
                total += tank.fill(reagent, amount - total, simulate);
                filled += 1;
                if total >= amount || filled >= fillable {
                    return total;
                }
            }
            if filled >= fillable {
                return total;
            }
        }
        total
    }

    pub fn drain(&mut self, reagent: Reagent, amount: u32, simulate: bool) -> u32 {
        let mut taken = 0;
        for tank in self
            .tanks
            .iter_mut()
            .filter(|t| t.reagent() == Some(reagent))
        {
            if taken >= amount {
                break;
            }
            taken += tank
                .drain(amount - taken, simulate)
                .map_or(0, |(_, units)| units);
        }
        taken
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routes {
    pub targets: BTreeMap<String, Vec<[i32; 3]>>,
}

impl Routes {
    fn count(&self) -> usize {
        self.targets.values().map(Vec::len).sum()
    }

    pub fn add(&mut self, reagent: Reagent, offset: [i32; 3], max: usize) -> bool {
        if self.count() >= max || offset == [0, 0, 0] {
            return false;
        }
        self.targets
            .entry(reagent.id().to_string())
            .or_default()
            .push(offset);
        true
    }

    pub fn remove(&mut self, reagent: Reagent, offset: [i32; 3]) -> bool {
        let Some(list) = self.targets.get_mut(reagent.id()) else {
            return false;
        };
        match list.iter().position(|o| *o == offset) {
            Some(i) => {
                list.remove(i);
                true
            }
            None => false,
        }
    }

    pub fn each(&self) -> impl Iterator<Item = (Reagent, [i32; 3])> + '_ {
        self.targets.iter().flat_map(|(id, list)| {
            let reagent = Reagent::from_id(id);
            list.iter().filter_map(move |o| reagent.map(|r| (r, *o)))
        })
    }
}

const BEAM_PERIOD: i64 = 100;
const BEAM_SPEED: f64 = 0.3;

pub fn beam_at(offset: [i32; 3], game_time: i64) -> Option<[f64; 3]> {
    let offset = offset.map(f64::from);
    let length = offset.iter().map(|d| d * d).sum::<f64>().sqrt();
    let at = |tick: i64| offset.map(|d| 0.5 + d / length * BEAM_SPEED * tick as f64);
    let near = |tick: i64| {
        let left: f64 = at(tick)
            .iter()
            .zip(offset)
            .map(|(p, d)| (p - d).powi(2))
            .sum();
        left <= 1.0
    };
    let tick = game_time.rem_euclid(BEAM_PERIOD);
    (length > 0.0 && !(0..=tick).any(near)).then(|| at(tick))
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Conduit {
    pub tanks: Segmented,
    pub routes: Routes,
    pub buffer: Option<ReagentTank>,
    pub progress: i32,
}
