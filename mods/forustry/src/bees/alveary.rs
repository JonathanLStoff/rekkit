use super::housing::Kind;
use super::{Bee, Modifier};
use crate::genetics::below;
use crate::machines::{recipes, scaled};
use rekkit_core::fluid::FluidTank;
use rekkit_core::grid::BlockPos;
use rekkit_core::multiblock::MultiblockShape;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

pub const PLAIN: &str = "forustry:alveary_plain";
pub const ENTRANCE: &str = "forustry:alveary_entrance";

pub const JELLY: &str = "forustry:royal_jelly";
const SWARM_CHANCE: i32 = 10;
pub const SILK: &str = "forustry:woven_silk";

pub const TANK: u32 = 10_000;

pub const RF_CAPACITY: i32 = scaled(2000);
pub const RF_IN: i32 = scaled(1000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Plain,
    Entrance,
    Swarmer,
    Fan,
    Heater,
    Hygroregulator,
    Stabiliser,
    Sieve,
}

impl Part {
    pub const ALL: [Self; 8] = [
        Self::Plain,
        Self::Entrance,
        Self::Swarmer,
        Self::Fan,
        Self::Heater,
        Self::Hygroregulator,
        Self::Stabiliser,
        Self::Sieve,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Plain => "alveary_plain",
            Self::Entrance => "alveary_entrance",
            Self::Swarmer => "alveary_swarmer",
            Self::Fan => "alveary_fan",
            Self::Heater => "alveary_heater",
            Self::Hygroregulator => "alveary_hygroregulator",
            Self::Stabiliser => "alveary_stabiliser",
            Self::Sieve => "alveary_sieve",
        }
    }

    pub fn of(id: &str) -> Option<Self> {
        let name = id.strip_prefix("forustry:")?;
        Self::ALL.into_iter().find(|part| part.name() == name)
    }

    pub const fn slots(self) -> usize {
        match self {
            Self::Plain => Kind::Alveary.slots(),
            Self::Swarmer => 4,
            Self::Hygroregulator => 1,
            Self::Sieve => 5,
            _ => 0,
        }
    }

    pub fn accepts(self, slot: usize, item: &str) -> bool {
        match self {
            Self::Plain | Self::Entrance => Kind::Alveary.accepts(slot, item),
            Self::Swarmer => slot < self.slots() && item == JELLY,
            Self::Hygroregulator => {
                let held = recipes::contents(item);
                slot == 0 && held.is_some_and(|(held, _)| recipe(&held.fluid_id).is_some())
            }
            Self::Sieve => slot == 4 && item == SILK,
            _ => false,
        }
    }

    pub const fn climatiser(self) -> Option<(f32, [f32; 2])> {
        match self {
            Self::Fan => Some((-0.01, [0.05, 2.5])),
            Self::Heater => Some((0.01, [0.0, 2.5])),
            _ => None,
        }
    }
}

pub trait Site {
    fn block(&self, pos: [i32; 3]) -> String;

    fn slab(&self, pos: [i32; 3]) -> bool;

    fn opaque(&self, pos: [i32; 3]) -> bool;
}

pub fn whole(site: &dyn Site, centre: [i32; 3]) -> bool {
    const ANY: &str = "forustry:alveary";
    let [x, y, z] = centre;
    let shape = MultiblockShape::SolidCuboid {
        width: 3,
        height: 3,
        depth: 3,
        block_id: ANY.into(),
    };
    let part = |pos| Part::of(&site.block(pos));
    let one = |BlockPos(a, b, c)| part([a, b, c]).map(|_| ANY.to_string());
    if site.block(centre) != PLAIN || !shape.validate_at(BlockPos(x - 1, y - 1, z - 1), one) {
        return false;
    }
    let near = || (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b)));
    let roof = near().all(|(a, b)| {
        let top = part([x + a, y + 1, z + b]);
        matches!(top, Some(Part::Plain | Part::Entrance)) && site.slab([x + a, y + 2, z + b])
    });
    let air = (-2..=2).all(|a: i32| {
        (-2..=2).all(|b: i32| a.abs().max(b.abs()) < 2 || !site.opaque([x + a, y + 1, z + b]))
    });

    let alone = near().all(|(a, b)| {
        let outside = [
            [x - 2, y + a, z + b],
            [x + 2, y + a, z + b],
            [x + a, y + b, z - 2],
            [x + a, y + b, z + 2],
            [x + a, y - 2, z + b],
        ];
        outside.into_iter().all(|pos| part(pos).is_none())
    });
    roof && air && alone
}

pub fn wall(dx: i32, dz: i32) -> Option<&'static str> {
    match dx * dz {
        0 => None,

        ..0 => Some("left"),
        _ => Some("right"),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub temperature: f32,
    pub humidity: f32,
}

fn held_within(change: f32, by: f32, [floor, ceiling]: [f32; 2], biome: f32) -> f32 {
    (change + by).max(floor - biome).min(ceiling - biome)
}

impl Change {
    pub fn heat(&mut self, by: f32, bounds: [f32; 2], biome: f32) {
        self.temperature = held_within(self.temperature, by, bounds, biome);
    }

    pub fn wet(&mut self, by: f32, bounds: [f32; 2], biome: f32) {
        self.humidity = held_within(self.humidity, by, bounds, biome);
    }

    pub fn fade(&mut self) {
        for change in [&mut self.temperature, &mut self.humidity] {
            *change *= 0.95;
            if change.abs() <= 0.001 {
                *change = 0.0;
            }
        }
    }
}

pub fn climatise(rf: &mut i32, working: &mut i32) -> bool {
    if *working < 20 && *rf >= 50 {
        *rf -= 50;
        *working += 5;
    }
    if *working <= 0 {
        return false;
    }
    *working -= 1;
    true
}

const RECIPES: [(&str, i32, f32, f32); 3] = [
    ("minecraft:water", 1, 0.01, -0.005),
    ("minecraft:lava", 10, -0.01, 0.005),
    ("forustry:fluid_ice", 10, 0.02, -0.01),
];

fn recipe(fluid: &str) -> Option<(&'static str, i32, f32, f32)> {
    RECIPES.into_iter().find(|recipe| recipe.0 == fluid)
}

pub fn fluids() -> impl Iterator<Item = &'static str> {
    RECIPES.into_iter().map(|recipe| recipe.0)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hygro {
    transfer: i32,
    liquid: String,
}

impl Hygro {
    pub fn run(&mut self, tank: &mut FluidTank) -> Option<(f32, f32)> {
        if self.transfer <= 0
            && let Some((fluid, ticks, ..)) = tank.fluid_id().and_then(recipe)
        {
            tank.drain(1, true);
            self.liquid = fluid.into();
            self.transfer = ticks;
        }
        if self.transfer <= 0 {
            return None;
        }
        self.transfer -= 1;
        let now = recipe(&self.liquid);
        if now.is_none() {
            self.transfer = 0;
        }
        now.map(|(_, _, humidity, temperature)| (humidity, temperature))
    }
}

pub fn pour(tank: &mut FluidTank, item: &str) -> Option<Option<String>> {
    let (held, empty) = recipes::contents(item)?;
    recipe(&held.fluid_id)?;
    if tank.fill(held.clone(), false) != held.amount_mb {
        return None;
    }
    tank.fill(held, true);
    Some(empty)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Swarmer {
    pub pending: Vec<Bee>,
}

impl Swarmer {
    pub fn induce(&mut self, queen: &Bee, rng: &mut XorShift64) {
        if below(rng, 1000) < SWARM_CHANCE {
            let mut princess = queen.clone();
            princess.natural = false;
            self.pending.push(princess);
        }
    }
}

pub fn sieve(had: (bool, usize), now: (bool, usize)) -> (bool, bool) {
    let pollen_taken = now.1 < had.1;
    (
        now.0 && pollen_taken,
        had.0 && !now.0 && !pollen_taken && now.1 > 0,
    )
}

pub fn modifier(stabilised: bool) -> Modifier {
    let own = Kind::Alveary.modifier();
    if stabilised {
        Modifier {
            mutation: 0.0,
            ..own
        }
    } else {
        own
    }
}
