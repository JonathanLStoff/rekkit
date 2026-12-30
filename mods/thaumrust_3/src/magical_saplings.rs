//! Greatwood and silverwood saplings (`BlockCustomPlant` 0 and 1): the soil and light they need, how often they grow,
//! and what a silverwood costs. The trees are those of [`tree_shape`](crate::worldgen::tree_shape); what stays of a
//! sapling in too little light is [`stays`](crate::magical_flowers::stays), as for the flowers. Nothing is saved.

use rekkit_core::util::XorShift64;

use crate::worldgen::silverwood::SILVERWOOD;
use crate::worldgen::tree_shape::{GREATWOOD, TreeShape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sapling {
    Greatwood,
    Silverwood,
}

/// What a sapling stands on. A tree wants grass or dirt, so on farmland it only waits.
pub const SOILS: [&str; 3] = [
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:farmland",
];

/// The light the block above a sapling needs, the sky's as dark as it is at that time.
pub const LIGHT_TO_GROW: i32 = 9;

impl Sapling {
    pub const ALL: [Self; 2] = [Self::Greatwood, Self::Silverwood];

    pub fn id(self) -> &'static str {
        match self {
            Self::Greatwood => "thaumrust_3:greatwood_sapling",
            Self::Silverwood => "thaumrust_3:silverwood_sapling",
        }
    }

    /// One random tick in this many grows it.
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

/// Whether there is light enough to grow, by the lamps' and the sky's light above the sapling.
pub fn bright_enough(lamps: i32, sky: i32, sky_darken: i32) -> bool {
    lamps.max(sky - sky_darken) >= LIGHT_TO_GROW
}

/// The level of the pure node a silverwood makes.
pub fn node_level(rng: &mut XorShift64) -> i32 {
    50 + rng.below(50) as i32
}

/// The vis a silverwood costs: half as much again as its node gets.
pub fn silverwood_cost(node_level: i32) -> i32 {
    node_level * 3 / 2
}

/// Where the node of a silverwood is: in the middle of the block above the sapling's place.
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
        // At midnight the sky is darkened by 11.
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
        // Farmland is neither grass nor dirt, so the tree is told `Other` there.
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
