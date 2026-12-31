use super::Bee;
use crate::genetics::climate::{self, Humidity, Temperature};

#[rustfmt::skip]
pub const HABITATS: [(&str, &[&str]); 12] = [
    ("ocean", &["beach", "snowy_beach", "stony_shore"]),
    ("plains", &["plains", "sunflower_plains", "meadow", "savanna", "savanna_plateau", "windswept_savanna"]),
    ("desert", &["desert", "badlands", "eroded_badlands", "wooded_badlands"]),
    ("forest", &["forest", "flower_forest", "birch_forest", "old_growth_birch_forest", "dark_forest", "pale_garden", "dappled_forest",
        "cherry_grove", "taiga", "snowy_taiga", "old_growth_pine_taiga", "old_growth_spruce_taiga", "grove",
        "windswept_forest", "sparse_jungle", "wooded_badlands"]),
    ("jungle", &["jungle", "sparse_jungle", "bamboo_jungle"]),
    ("taiga", &["taiga", "snowy_taiga", "old_growth_pine_taiga", "old_growth_spruce_taiga", "grove"]),
    ("hills", &["windswept_hills", "windswept_gravelly_hills", "windswept_forest", "windswept_savanna", "meadow",
        "cherry_grove", "grove", "snowy_slopes", "jagged_peaks", "frozen_peaks", "stony_peaks"]),
    ("swamp", &["swamp", "mangrove_swamp"]),
    ("snow", &["snowy_plains", "ice_spikes", "snowy_taiga", "grove", "snowy_slopes", "jagged_peaks", "frozen_peaks"]),
    ("mushroom", &["mushroom_fields"]),
    ("nether", &["nether_wastes", "soul_sand_valley", "crimson_forest", "warped_forest", "basalt_deltas"]),
    ("end", &["the_end", "end_highlands", "end_midlands", "end_barrens", "small_end_islands"]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Realm {
    Overworld,
    Nether,
    End,
}

impl Realm {
    pub fn of(biome: &str) -> Self {
        let name = biome.strip_prefix("minecraft:").unwrap_or(biome);
        match name {
            _ if HABITATS[10].1.contains(&name) => Self::Nether,
            _ if HABITATS[11].1.contains(&name) => Self::End,
            _ => Self::Overworld,
        }
    }
}

fn skipped(name: &str) -> bool {
    HABITATS[0].1.contains(&name)
        || name.ends_with("ocean")
        || name.ends_with("river")
        || matches!(
            name,
            "the_void"
                | "deep_dark"
                | "dripstone_caves"
                | "ice_caves"
                | "lush_caves"
                | "sulfur_caves"
        )
}

pub fn targets(bee: &Bee, realm: Realm) -> Vec<&'static str> {
    climate::biomes()
        .filter(|name| Realm::of(name) == realm && !skipped(name))
        .filter(|name| {
            let (heat, wet) = climate::of_biome(name);
            let heat = match realm {
                Realm::Nether => Temperature::Hellish,
                _ => Temperature::of(heat),
            };
            bee.stands(heat, Humidity::of(wet))
        })
        .collect()
}

pub const ROUNDS: [(i32, i32); 3] = [(1600, 32), (6400, 64), (10_000, 80)];

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub targets: Vec<&'static str>,
    pub center: [i32; 3],
    pub found: Option<[i32; 3]>,
    best: Option<[i32; 3]>,
    round: usize,
    next: usize,
}

fn apart(a: [i32; 3], b: [i32; 3]) -> i32 {
    f64::from(a[0] - b[0]).hypot(f64::from(a[2] - b[2])).ceil() as i32
}

impl Search {
    pub fn new(targets: Vec<&'static str>, center: [i32; 3]) -> Self {
        Self {
            targets,
            center,
            found: None,
            best: None,
            round: 0,
            next: 0,
        }
    }

    pub fn slow(&self) -> bool {
        self.round + 1 == ROUNDS.len()
    }

    pub fn ask(&self) -> Option<(&'static str, i32, i32)> {
        let biome = *self.targets.get(self.next)?;
        let (radius, step) = ROUNDS[self.round];

        let near = self.best.map_or(radius, |at| apart(at, self.center));
        Some((biome, radius.min(near), step))
    }

    pub fn answer(&mut self, at: Option<[i32; 3]>, here: [i32; 3]) {
        let away = |at: [i32; 3]| apart(at, self.center);
        self.best = self.best.into_iter().chain(at).min_by_key(|&at| away(at));
        self.next += 1;
        if self.next < self.targets.len() {
            return;
        }
        self.next = 0;
        self.found = self.best;
        self.round += 1;
        if self.round == ROUNDS.len() {
            self.round = 0;
            self.center = here;
        }
    }
}
