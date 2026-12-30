//! The grave block (`TileEntityGrave`): what it stands on, and what it calls up at night.

/// The names it is saved under.
pub const NAME: &str = "perishedUsername";
pub const ON_SOIL: &str = "onSoil";
pub const MESSAGE: &str = "Message";

/// How many slots a grave has: more than a player can carry, for what other mods add to the drops.
/// The original makes as many as there are stacks.
pub const SLOTS: usize = 256;

/// What a robbed grave wears off the shovel.
pub const WEAR: i32 = 2;
/// How long rain and thunder last after a robbery that went wrong, in ticks.
pub const STORM: i32 = 700;

/// How far from the grave its guards are counted, in blocks.
pub const GUARDED: f64 = 7.0;
/// From this many on, no more come.
pub const GUARDS: usize = 5;

/// Whether the drawing has a bed of earth on this block.
pub fn is_soil(below: &str) -> bool {
    matches!(below, "minecraft:dirt" | "minecraft:grass_block")
}

/// What stands up from a grave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    Skeleton,
    Bat,
}

impl Guard {
    /// By a roll from 0 to 1.
    pub fn rolled(roll: f64) -> Self {
        if roll < 0.5 {
            Self::Skeleton
        } else {
            Self::Bat
        }
    }

    pub fn kind(self) -> &'static str {
        match self {
            Self::Skeleton => "minecraft:skeleton",
            Self::Bat => "minecraft:bat",
        }
    }

    /// Its width and height, in blocks.
    pub fn size(self) -> [f64; 2] {
        match self {
            Self::Skeleton => [0.6, 1.8],
            Self::Bat => [0.5, 0.9],
        }
    }
}

/// The light at a grave: that of blocks, and that of the sky, whole and as night and weather leave
/// it.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub block: i32,
    pub sky: i32,
    pub sky_now: i32,
}

/// Whether it is dark enough (`EntityMob.isValidLightLevel`, `EntityBat.getCanSpawnHere`): the light
/// a mob of 1.7.10 stands up in, not today's.
///
/// `roll` gives a number from 0 up to, but without, the one it gets.
pub fn is_dark(guard: Guard, y: i32, light: Light, mut roll: impl FnMut(i32) -> i32) -> bool {
    let now = light.block.max(light.sky_now);
    match guard {
        Guard::Skeleton => light.sky <= roll(32) && now <= roll(8),
        Guard::Bat => y < 63 && roll(2) == 0 && now <= roll(4),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Light = Light {
        block: 0,
        sky: 0,
        sky_now: 0,
    };

    #[test]
    fn only_dirt_and_grass_are_soil() {
        assert!(is_soil("minecraft:dirt") && is_soil("minecraft:grass_block"));
        for other in ["minecraft:stone", "minecraft:podzol", "minecraft:sand"] {
            assert!(!is_soil(other));
        }
    }

    #[test]
    fn half_of_the_guards_are_bats() {
        assert_eq!(Guard::rolled(0.499), Guard::Skeleton);
        assert_eq!(Guard::rolled(0.5), Guard::Bat);
    }

    #[test]
    fn a_skeleton_needs_the_dark() {
        let lowest = |_| 0;
        let highest = |below: i32| below - 1;
        assert!(is_dark(Guard::Skeleton, 100, DARK, lowest));
        let torch = Light { block: 8, ..DARK };
        assert!(!is_dark(Guard::Skeleton, 100, torch, highest));
        let night = Light {
            sky: 15,
            sky_now: 4,
            ..DARK
        };
        assert!(is_dark(Guard::Skeleton, 100, night, highest));
        assert!(!is_dark(Guard::Skeleton, 100, night, lowest));
        let day = Light {
            sky_now: 15,
            ..night
        };
        assert!(!is_dark(Guard::Skeleton, 100, day, highest));
    }

    #[test]
    fn a_bat_needs_the_dark_under_the_ground() {
        assert!(is_dark(Guard::Bat, 62, DARK, |_| 0));
        assert!(!is_dark(Guard::Bat, 63, DARK, |_| 0));
        assert!(!is_dark(Guard::Bat, 62, DARK, |_| 1));
        let torch = Light { block: 1, ..DARK };
        assert!(!is_dark(Guard::Bat, 62, torch, |_| 0));
    }
}
