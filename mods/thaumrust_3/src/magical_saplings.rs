use rekkit_core::util::XorShift64;

use crate::worldgen::silverwood::SILVERWOOD;
use crate::worldgen::tree_shape::{GREATWOOD, TreeShape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sapling {
    Greatwood,
    Silverwood,
}

pub const SOILS: [&str; 3] = [
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:farmland",
];

pub const LIGHT_TO_GROW: i32 = 9;

impl Sapling {
    pub const ALL: [Self; 2] = [Self::Greatwood, Self::Silverwood];

    pub fn id(self) -> &'static str {
        match self {
            Self::Greatwood => "thaumrust_3:greatwood_sapling",
            Self::Silverwood => "thaumrust_3:silverwood_sapling",
        }
    }

    pub fn growth_odds(self) -> i32 {
        match self {
            Self::Greatwood => 25,
            Self::Silverwood => 50,
        }
    }

    pub fn shape(self) -> &'static TreeShape {
        match self {
            Self::Greatwood => &GREATWOOD,
            Self::Silverwood => &SILVERWOOD,
        }
    }
}

pub fn bright_enough(lamps: i32, sky: i32, sky_darken: i32) -> bool {
    lamps.max(sky - sky_darken) >= LIGHT_TO_GROW
}

pub fn node_level(rng: &mut XorShift64) -> i32 {
    50 + rng.below(50) as i32
}

pub fn silverwood_cost(node_level: i32) -> i32 {
    node_level * 3 / 2
}

pub fn node_place([x, y, z]: [i32; 3]) -> [f64; 3] {
    [x, y + 1, z].map(|at| f64::from(at) + 0.5)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::worldgen::tree_shape::{Here, grow};

    #[test]
    fn grows_one_random_tick_in_25_or_50() {
        assert_eq!(Sapling::Greatwood.growth_odds(), 25);
        assert_eq!(Sapling::Silverwood.growth_odds(), 50);
    }

    #[test]
    fn stands_on_grass_dirt_and_farmland_only() {
        for soil in ["grass_block", "dirt", "farmland"] {
            assert!(SOILS.contains(&format!("minecraft:{soil}").as_str()));
        }
        for other in ["stone", "sand", "gravel", "podzol"] {
            assert!(!SOILS.contains(&format!("minecraft:{other}").as_str()));
        }
    }

    #[test]
    fn grows_in_light_9_of_lamps_or_the_sky_of_the_hour() {
        assert!(bright_enough(9, 0, 0));
        assert!(!bright_enough(8, 0, 0));
        assert!(bright_enough(0, 15, 0));

        assert!(!bright_enough(8, 15, 11));
        assert!(bright_enough(9, 15, 11));
    }

    #[test]
    fn a_silverwood_costs_half_as_much_again_as_its_node() {
        let mut rng = XorShift64::new(3);
        let levels: BTreeSet<i32> = (0..5000).map(|_| node_level(&mut rng)).collect();
        assert_eq!(levels, (50..100).collect());
        for level in levels {
            assert_eq!(silverwood_cost(level), (level as f32 * 1.5) as i32);
        }
        assert_eq!((silverwood_cost(50), silverwood_cost(99)), (75, 148));
        assert_eq!(node_place([3, -5, 7]), [3.5, -3.5, 7.5]);
    }

    #[test]
    fn no_tree_grows_from_farmland() {
        for sapling in Sapling::ALL {
            for seed in 0..50 {
                let over = |ground: Here| {
                    grow(sapling.shape(), seed, [0, 64, 0], |[_, y, _]| {
                        if y < 64 { ground } else { Here::Free }
                    })
                };
                assert!(over(Here::Soil).is_some());
                assert_eq!(over(Here::Other), None);
            }
        }
    }
}
