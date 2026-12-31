//! Temperature and humidity as Forestry sorts them (`EnumTemperature`, `EnumHumidity`, `ClimateUtil`).

use super::Tolerance;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Temperature {
    /// The enum's first constant, which no biome has: a step below icy is still a step.
    None,
    Icy,
    Cold,
    Normal,
    Warm,
    Hot,
    Hellish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Humidity {
    Arid,
    Normal,
    Damp,
}

impl Temperature {
    pub fn of(value: f32) -> Self {
        match value {
            v if v > 1.0 => Self::Hot,
            v if v > 0.85 => Self::Warm,
            v if v > 0.35 => Self::Normal,
            v if v > 0.0 => Self::Cold,
            _ => Self::Icy,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::None | Self::Icy => "Icy",
            Self::Cold => "Cold",
            Self::Normal => "Normal",
            Self::Warm => "Warm",
            Self::Hot => "Hot",
            Self::Hellish => "Hellish",
        }
    }
}

impl Humidity {
    pub fn of(value: f32) -> Self {
        match value {
            v if v > 0.85 => Self::Damp,
            v if v >= 0.3 => Self::Normal,
            _ => Self::Arid,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Arid => "Arid",
            Self::Normal => "Normal",
            Self::Damp => "Damp",
        }
    }
}

/// Whether `there` is within what a species of climate `own` stands. Both enums are ordered the same way.
fn within(there: i32, own: i32, tolerance: Tolerance) -> bool {
    (own - i32::from(tolerance.down)..=own + i32::from(tolerance.up)).contains(&there)
}

pub fn stands_heat(there: Temperature, own: Temperature, tolerance: Tolerance) -> bool {
    within(there as i32, own as i32, tolerance)
}

pub fn stands_wet(there: Humidity, own: Humidity, tolerance: Tolerance) -> bool {
    within(there as i32, own as i32, tolerance)
}

/// (temperature, rainfall) of a vanilla biome, as its own file has them; hellish ones are the Nether's.
#[rustfmt::skip]
const BIOMES: &[(&str, f32, f32)] = &[
    ("badlands", 2.0, 0.0), ("bamboo_jungle", 0.95, 0.9), ("basalt_deltas", 2.0, 0.0), ("beach", 0.8, 0.4),
    ("birch_forest", 0.6, 0.6), ("cherry_grove", 0.5, 0.8), ("cold_ocean", 0.5, 0.5), ("crimson_forest", 2.0, 0.0),
    ("dark_forest", 0.7, 0.8), ("deep_cold_ocean", 0.5, 0.5), ("deep_dark", 0.8, 0.4), ("deep_frozen_ocean", 0.5, 0.5),
    ("deep_lukewarm_ocean", 0.5, 0.5), ("deep_ocean", 0.5, 0.5), ("desert", 2.0, 0.0), ("dripstone_caves", 0.8, 0.4),
    ("end_barrens", 0.5, 0.5), ("end_highlands", 0.5, 0.5), ("end_midlands", 0.5, 0.5), ("eroded_badlands", 2.0, 0.0),
    ("flower_forest", 0.7, 0.8), ("forest", 0.7, 0.8), ("frozen_ocean", 0.0, 0.5), ("frozen_peaks", -0.7, 0.9),
    ("frozen_river", 0.0, 0.5), ("grove", -0.2, 0.8), ("ice_spikes", 0.0, 0.5), ("jagged_peaks", -0.7, 0.9),
    ("jungle", 0.95, 0.9), ("lukewarm_ocean", 0.5, 0.5), ("lush_caves", 0.5, 0.5), ("mangrove_swamp", 0.8, 0.9),
    ("meadow", 0.5, 0.8), ("mushroom_fields", 0.9, 1.0), ("nether_wastes", 2.0, 0.0), ("ocean", 0.5, 0.5),
    ("old_growth_birch_forest", 0.6, 0.6), ("old_growth_pine_taiga", 0.3, 0.8), ("old_growth_spruce_taiga", 0.25, 0.8),
    ("pale_garden", 0.7, 0.8), ("plains", 0.8, 0.4), ("river", 0.5, 0.5), ("savanna", 2.0, 0.0),
    ("savanna_plateau", 2.0, 0.0), ("small_end_islands", 0.5, 0.5), ("snowy_beach", 0.05, 0.3), ("snowy_plains", 0.0, 0.5),
    ("snowy_slopes", -0.3, 0.9), ("snowy_taiga", -0.5, 0.4), ("soul_sand_valley", 2.0, 0.0), ("sparse_jungle", 0.95, 0.8),
    ("stony_peaks", 1.0, 0.3), ("stony_shore", 0.2, 0.3), ("sunflower_plains", 0.8, 0.4), ("swamp", 0.8, 0.9),
    ("taiga", 0.25, 0.8), ("the_end", 0.5, 0.5), ("the_void", 0.5, 0.5), ("warm_ocean", 0.5, 0.5),
    ("warped_forest", 2.0, 0.0), ("windswept_forest", 0.2, 0.3), ("windswept_gravelly_hills", 0.2, 0.3),
    ("windswept_hills", 0.2, 0.3), ("windswept_savanna", 2.0, 0.0), ("wooded_badlands", 2.0, 0.0),
];

/// The vanilla biomes, without `minecraft:`.
pub fn biomes() -> impl Iterator<Item = &'static str> {
    BIOMES.iter().map(|(name, _, _)| *name)
}

/// (temperature, rainfall) of a biome.
// shortcut: another mod's biome counts as mild, until the engine tells a biome's climate
pub fn of_biome(id: &str) -> (f32, f32) {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let known = BIOMES.iter().find(|(biome, _, _)| *biome == name);
    known.map_or((0.5, 0.5), |(_, heat, wet)| (*heat, *wet))
}
