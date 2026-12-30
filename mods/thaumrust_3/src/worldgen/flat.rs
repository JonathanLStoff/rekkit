//! What a flat world's new chunks get (`ThaumcraftWorldGenerator#generateSurface`): no trees, cinderpearl or
//! structures, but the ores as everywhere.

/// Who puts the ores into a new chunk. Always one of the two, so that no chunk gets them twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OreSource {
    /// The placed features that the biome modifiers add.
    Features,
    /// The mod itself, once the chunk is in the world: a flat world may have its features off.
    Native,
}

pub fn ore_source(flat_world: bool) -> OreSource {
    if flat_world {
        OreSource::Native
    } else {
        OreSource::Features
    }
}

/// Whether plants (trees and cinderpearl patches) generate.
pub fn plants_generate(flat_world: bool) -> bool {
    !flat_world
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_world_gets_native_ores_and_no_plants() {
        assert_eq!(ore_source(true), OreSource::Native);
        assert!(!plants_generate(true));
    }

    #[test]
    fn a_normal_world_gets_both_from_its_features() {
        assert_eq!(ore_source(false), OreSource::Features);
        assert!(plants_generate(false));
    }
}
