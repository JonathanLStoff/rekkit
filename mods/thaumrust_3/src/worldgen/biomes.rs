//! Aura level, aspect and tree flags of each biome (`CommonProxy#registerBiomes`).
//!
//! The rows are the original's 1.4.7 biomes. Each lists the current biomes that
//! descend from it: renamed, split off, or taking its place in the world.

use crate::aspects::aspect::Aspect;

/// What the original registers for one biome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BiomeInfo {
    /// The aura level; a new node's vis follows it.
    pub aura: u16,
    pub aspect: Aspect,
    /// Registered for greatwoods, but the original never asks for it when it
    /// generates one: see [`trees_generate`].
    pub greatwood: bool,
    pub silverwood: bool,
}

impl BiomeInfo {
    /// Any biome without a row.
    pub const DEFAULT: Self = Self::new(200, Aspect::Unknown, false, false);

    const fn new(aura: u16, aspect: Aspect, greatwood: bool, silverwood: bool) -> Self {
        Self {
            aura,
            aspect,
            greatwood,
            silverwood,
        }
    }

    /// The element that picks the infused stone: air 1, fire 2, water 3, earth 4, vis 5.
    pub const fn element(self) -> u8 {
        self.aspect.element()
    }
}

/// One biome of the original.
struct Row {
    /// Its 1.4.7 name.
    #[cfg_attr(not(test), allow(dead_code))]
    original: &'static str,
    info: BiomeInfo,
    /// Its current descendants, without `minecraft:`. Empty when the game has
    /// merged the biome into another row's.
    current: &'static [&'static str],
}

const fn row(
    original: &'static str,
    aura: u16,
    aspect: Aspect,
    greatwood: bool,
    silverwood: bool,
    current: &'static [&'static str],
) -> Row {
    Row {
        original,
        info: BiomeInfo::new(aura, aspect, greatwood, silverwood),
        current,
    }
}

#[rustfmt::skip]
const ROWS: &[Row] = &[
    row("beach", 400, Aspect::Wind, false, false, &["beach", "snowy_beach", "stony_shore"]),
    row("desert", 300, Aspect::Fire, false, false, &["desert"]),
    row("desert hills", 300, Aspect::Fire, false, false, &[]),
    row("extreme hills", 500, Aspect::Rock, false, false,
        &["windswept_hills", "windswept_gravelly_hills", "stony_peaks"]),
    row("extreme hills edge", 600, Aspect::Rock, true, true, &["windswept_forest"]),
    row("forest", 700, Aspect::Wood, true, true,
        &["forest", "flower_forest", "birch_forest", "old_growth_birch_forest", "dark_forest", "pale_garden"]),
    row("forest hills", 700, Aspect::Wood, true, true, &[]),
    row("frozen ocean", 400, Aspect::Cold, false, false, &["frozen_ocean", "deep_frozen_ocean"]),
    row("frozen river", 400, Aspect::Cold, false, false, &["frozen_river"]),
    row("hell", 300, Aspect::Evil, false, false,
        &["nether_wastes", "soul_sand_valley", "crimson_forest", "warped_forest", "basalt_deltas"]),
    row("ice mountains", 300, Aspect::Cold, false, false, &["snowy_slopes", "frozen_peaks", "jagged_peaks"]),
    row("ice plains", 300, Aspect::Cold, false, true, &["snowy_plains", "ice_spikes"]),
    row("jungle", 800, Aspect::Plant, false, false, &["jungle", "bamboo_jungle"]),
    row("jungle hills", 800, Aspect::Plant, false, true, &["sparse_jungle"]),
    row("mushroom island", 1000, Aspect::Fungus, false, false, &["mushroom_fields"]),
    row("mushroom island shore", 1000, Aspect::Fungus, false, false, &[]),
    row("ocean", 500, Aspect::Water, false, false,
        &["ocean", "deep_ocean", "cold_ocean", "deep_cold_ocean", "lukewarm_ocean", "deep_lukewarm_ocean", "warm_ocean"]),
    row("plains", 600, Aspect::Wind, false, true, &["plains", "sunflower_plains"]),
    row("river", 500, Aspect::Water, true, true, &["river"]),
    row("sky", 500, Aspect::Wind, false, false,
        &["the_end", "end_highlands", "end_midlands", "end_barrens", "small_end_islands"]),
    row("swampland", 700, Aspect::Water, false, false, &["swamp", "mangrove_swamp"]),
    row("taiga", 700, Aspect::Wind, true, false,
        &["taiga", "snowy_taiga", "old_growth_pine_taiga", "old_growth_spruce_taiga"]),
    row("taiga hills", 600, Aspect::Wind, true, false, &["grove"]),
];

/// The row of a biome by its id ("minecraft:plains" or "plains"), or
/// [`BiomeInfo::DEFAULT`] for a biome the original has no ancestor of.
pub fn biome_info(biome: &str) -> BiomeInfo {
    let name = biome.strip_prefix("minecraft:").unwrap_or(biome);
    ROWS.iter()
        .find(|row| row.current.contains(&name))
        .map_or(BiomeInfo::DEFAULT, |row| row.info)
}

/// Every current biome with a row, without `minecraft:`.
pub fn known_biomes() -> impl Iterator<Item = &'static str> {
    ROWS.iter().flat_map(|row| row.current.iter().copied())
}

/// Whether greatwoods and silverwoods generate in this biome. The original's
/// `generateGreatwood` asks for the silverwood flag, so both trees follow it and
/// a taiga, with only the greatwood flag, has neither. The port keeps this.
pub fn trees_generate(biome: &str) -> bool {
    biome_info(biome).silverwood
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Original name, aura, aspect, element, greatwood, silverwood, a current biome.
    type Expected = (
        &'static str,
        u16,
        Aspect,
        u8,
        bool,
        bool,
        Option<&'static str>,
    );

    #[rustfmt::skip]
    const EXPECTED: [Expected; 23] = [
        ("beach", 400, Aspect::Wind, 1, false, false, Some("beach")),
        ("desert", 300, Aspect::Fire, 2, false, false, Some("desert")),
        ("desert hills", 300, Aspect::Fire, 2, false, false, None),
        ("extreme hills", 500, Aspect::Rock, 4, false, false, Some("windswept_hills")),
        ("extreme hills edge", 600, Aspect::Rock, 4, true, true, Some("windswept_forest")),
        ("forest", 700, Aspect::Wood, 4, true, true, Some("forest")),
        ("forest hills", 700, Aspect::Wood, 4, true, true, None),
        ("frozen ocean", 400, Aspect::Cold, 3, false, false, Some("frozen_ocean")),
        ("frozen river", 400, Aspect::Cold, 3, false, false, Some("frozen_river")),
        ("hell", 300, Aspect::Evil, 5, false, false, Some("nether_wastes")),
        ("ice mountains", 300, Aspect::Cold, 3, false, false, Some("snowy_slopes")),
        ("ice plains", 300, Aspect::Cold, 3, false, true, Some("snowy_plains")),
        ("jungle", 800, Aspect::Plant, 4, false, false, Some("jungle")),
        ("jungle hills", 800, Aspect::Plant, 4, false, true, Some("sparse_jungle")),
        ("mushroom island", 1000, Aspect::Fungus, 4, false, false, Some("mushroom_fields")),
        ("mushroom island shore", 1000, Aspect::Fungus, 4, false, false, None),
        ("ocean", 500, Aspect::Water, 3, false, false, Some("ocean")),
        ("plains", 600, Aspect::Wind, 1, false, true, Some("plains")),
        ("river", 500, Aspect::Water, 3, true, true, Some("river")),
        ("sky", 500, Aspect::Wind, 1, false, false, Some("the_end")),
        ("swampland", 700, Aspect::Water, 3, false, false, Some("swamp")),
        ("taiga", 700, Aspect::Wind, 1, true, false, Some("taiga")),
        ("taiga hills", 600, Aspect::Wind, 1, true, false, Some("grove")),
    ];

    #[test]
    fn every_row_is_the_originals() {
        assert_eq!(ROWS.len(), EXPECTED.len());
        for (row, (name, aura, aspect, element, greatwood, silverwood, current)) in
            ROWS.iter().zip(EXPECTED)
        {
            assert_eq!(row.original, name);
            let info = BiomeInfo {
                aura,
                aspect,
                greatwood,
                silverwood,
            };
            assert_eq!(row.info, info, "{name}");
            assert_eq!(row.info.element(), element, "{name}");
            assert_eq!(row.current.first().copied(), current, "{name}");
        }
    }

    #[test]
    fn every_current_biome_finds_its_own_row() {
        let mut seen = HashSet::new();
        for row in ROWS {
            for &name in row.current {
                assert!(seen.insert(name), "{name} is in two rows");
                assert_eq!(biome_info(name), row.info, "{name}");
                assert_eq!(biome_info(&format!("minecraft:{name}")), row.info, "{name}");
            }
        }
    }

    #[test]
    fn the_known_biomes_are_those_of_every_row() {
        let known: Vec<_> = known_biomes().collect();
        let listed: usize = ROWS.iter().map(|row| row.current.len()).sum();
        assert_eq!(known.len(), listed);
        for name in ["beach", "desert", "the_end", "grove"] {
            assert!(known.contains(&name), "{name}");
        }
    }

    #[test]
    fn other_biomes_have_the_default() {
        for name in ["the_void", "minecraft:savanna", "othermod:plains", ""] {
            let info = biome_info(name);
            assert_eq!(info, BiomeInfo::DEFAULT, "{name}");
            assert_eq!((info.aura, info.element()), (200, 1));
            assert!(!info.greatwood && !info.silverwood);
        }
    }

    #[test]
    fn both_trees_follow_the_silverwood_flag() {
        for name in [
            "forest",
            "plains",
            "river",
            "snowy_plains",
            "windswept_forest",
            "sparse_jungle",
        ] {
            assert!(trees_generate(name), "{name}");
        }
        assert!(biome_info("taiga").greatwood);
        for name in [
            "taiga",
            "grove",
            "jungle",
            "windswept_hills",
            "desert",
            "the_void",
        ] {
            assert!(!trees_generate(name), "{name}");
        }
    }
}
