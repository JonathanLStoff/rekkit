#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OreSource {
    Features,

    Native,
}

pub fn ore_source(flat_world: bool) -> OreSource {
    if flat_world {
        OreSource::Native
    } else {
        OreSource::Features
    }
}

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
