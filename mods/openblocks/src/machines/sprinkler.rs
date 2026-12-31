//! What the sprinkler does each tick (`TileEntitySprinkler`), and what the water it counts as does
//! to the blocks around it: the original's block is made of the material water.

use super::sprinkler_rates::due;
use crate::xp::tank_fluid::FluidTank;
use crate::xp::xpjuice;

pub const SLOTS: usize = 9;
pub const WATER: &str = "minecraft:water";
pub const LAVA: &str = "minecraft:lava";
/// Water in a farmland's own layer or the one above wets it, so many blocks away.
const WETS: i32 = 4;

/// What the tank takes. The first one in keeps the other out.
pub fn takes(fluid: &str) -> bool {
    fluid == WATER || fluid == xpjuice::ID
}

/// What its tank holds, by the setting `sprinkler.internalTankCapacity`.
pub fn capacity(setting: i32) -> u32 {
    u32::try_from(setting).unwrap_or(0)
}

/// Whether the block `id` carries a sprinkler (`isSideSolid` of its top in the original's game).
/// `sturdy` and `full` are today's words for its top and for the whole block.
pub fn carries(id: &str, sturdy: bool, full: bool) -> bool {
    match id {
        "openblocks:tank" | "minecraft:hopper" => return true,
        "minecraft:ice" | "minecraft:frosted_ice" => return false,
        "minecraft:redstone_block" => return sturdy,
        _ => {}
    }
    let old = id.starts_with("minecraft:") || id.starts_with("openblocks:");
    // Glass, leaves and glowstone are full and carry nothing; what others make is asked no more
    // than for its top.
    let half = id.ends_with("_slab") || id.ends_with("_stairs") || id == "minecraft:snow";
    sturdy && (full || half || !old)
}

/// The settings a tick goes by.
#[derive(Clone, Copy, Debug)]
pub struct Rates {
    pub bonemeal: i32,
    pub water: i32,
}

/// What a sprinkler remembers beside its slots and its tank.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub ticks: i32,
    /// It had water when it last took some.
    pub enabled: bool,
    /// It had bone meal when it last took some, so it feeds more often.
    pub boosted: bool,
}

impl Work {
    /// One tick, after the tank was filled. `bonemeal` takes one from the slots, if there is any.
    /// True when the clients have to be told.
    pub fn tick(
        &mut self,
        rates: Rates,
        tank: &mut FluidTank,
        bonemeal: impl FnOnce() -> bool,
    ) -> bool {
        if due(self.ticks, rates.bonemeal) {
            self.boosted = bonemeal();
        }
        let drinks = due(self.ticks, rates.water);
        if drinks {
            self.enabled = tank.amount_mb() > 0;
            tank.drain(1, true);
        }
        self.ticks = self.ticks.wrapping_add(1);
        drinks
    }
}

/// The box of farmland a sprinkler wets, its high corner left out.
pub fn wets([x, y, z]: [i32; 3]) -> [[i32; 3]; 2] {
    [
        [x - WETS, y - 1, z - WETS],
        [x + WETS + 1, y + 1, z + WETS + 1],
    ]
}

/// What lava beside a sprinkler becomes, by its `level`: 0 is a source, 8 and more falls.
pub fn hardened(level: u8) -> Option<&'static str> {
    match level {
        0 => Some("minecraft:obsidian"),
        1..=4 => Some("minecraft:cobblestone"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xp::tank_fluid::stored;

    const RATES: Rates = Rates {
        bonemeal: 600,
        water: 20,
    };

    /// Runs `ticks` ticks with no supply; what is left, and the bone meal taken.
    fn run(work: &mut Work, tank: &mut FluidTank, rates: Rates, ticks: u32, meals: &mut u32) {
        for _ in 0..ticks {
            work.tick(rates, tank, || {
                let any = *meals > 0;
                *meals = meals.saturating_sub(1);
                any
            });
        }
    }

    #[test]
    fn takes_a_drop_each_twenty_ticks_and_stops_when_dry() {
        let (mut work, mut tank) = (Work::default(), stored(WATER, 50, 50));
        run(&mut work, &mut tank, RATES, 200, &mut 0);
        assert_eq!((tank.amount_mb(), work.enabled), (40, true));
        run(&mut work, &mut tank, RATES, 800, &mut 0);
        assert_eq!((tank.amount_mb(), work.enabled), (0, true));
        run(&mut work, &mut tank, RATES, 1, &mut 0);
        assert!(!work.enabled);
    }

    #[test]
    fn takes_one_bone_meal_in_six_hundred_ticks() {
        let (mut work, mut tank, mut meals) = (Work::default(), FluidTank::new(50), 2);
        run(&mut work, &mut tank, RATES, 600, &mut meals);
        assert_eq!((meals, work.boosted), (1, true));
        run(&mut work, &mut tank, RATES, 600, &mut meals);
        assert_eq!((meals, work.boosted), (0, true));
        run(&mut work, &mut tank, RATES, 1, &mut meals);
        assert!(!work.boosted);
    }

    #[test]
    fn a_rate_of_nothing_changes_nothing() {
        let still = Rates {
            bonemeal: 0,
            water: 0,
        };
        let mut work = Work {
            enabled: true,
            boosted: true,
            ticks: 0,
        };
        let (mut tank, mut meals) = (stored(WATER, 7, 50), 3);
        run(&mut work, &mut tank, still, 1300, &mut meals);
        assert_eq!((tank.amount_mb(), meals), (7, 3));
        assert!(work.enabled && work.boosted);
    }

    #[test]
    fn takes_water_and_experience_only() {
        assert!(takes("minecraft:water") && takes("openblocks:xpjuice"));
        assert!(!takes("minecraft:lava") && !takes("minecraft:milk"));
        assert_eq!((capacity(50), capacity(-1)), (50, 0));
    }

    #[test]
    fn stands_on_what_was_solid() {
        assert!(carries("minecraft:stone", true, true));
        assert!(carries("minecraft:oak_slab", true, false));
        assert!(!carries("minecraft:oak_slab", false, false));
        assert!(!carries("minecraft:glass", true, false));
        assert!(!carries("minecraft:ice", true, true));
        assert!(carries("minecraft:hopper", false, false));
        assert!(carries("openblocks:tank", true, false));
        assert!(carries("other:tank", true, false));
        assert!(!carries("other:pipe", false, false));
    }

    #[test]
    fn acts_as_water() {
        assert_eq!(wets([10, 64, 10]), [[6, 63, 6], [15, 65, 15]]);
        assert_eq!(hardened(0), Some("minecraft:obsidian"));
        assert_eq!(hardened(4), Some("minecraft:cobblestone"));
        assert_eq!((hardened(5), hardened(8)), (None, None));
    }
}
