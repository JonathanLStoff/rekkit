//! The sleeping bag (`ItemSleepingBag`): where and when one may sleep in it, and what becomes of
//! the sleep each tick. The bag itself never wakes anyone but for the day, as a bed.

pub const ITEM: &str = "openblocks:sleeping_bag";

/// How far a monster keeps the player awake, sideways and up or down.
const NEAR: [f64; 3] = [8.0, 5.0, 8.0];
/// The least size of the block under a sleeper, each way.
const SOLID: f64 = 0.5;
/// The sky gives this much less light from dusk to dawn, and in a thunderstorm.
const DARK: i32 = 4;

/// Why nobody sleeps here, in the original's order: the first one counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Ground,
    /// The Nether and the End.
    NoSky,
    Day,
    Monsters,
}

impl Refusal {
    /// The line in the chat. The original says nothing where there is no sky.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Self::Ground => Some("openblocks.misc.oh_no_ground"),
            Self::NoSky => None,
            Self::Day => Some("openblocks.misc.sleeping_bag.no_sleep"),
            Self::Monsters => Some("openblocks.misc.sleeping_bag.not_safe"),
        }
    }
}

/// What the game says of the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Whether nothing solid is where the feet are.
    pub free: bool,
    /// Whether the block below is solid enough.
    pub ground: bool,
    pub sky: bool,
    /// How much less light the sky gives.
    pub sky_darken: i32,
    pub monsters: bool,
}

pub fn may_sleep(place: Place) -> Result<(), Refusal> {
    if !place.free || !place.ground {
        Err(Refusal::Ground)
    } else if !place.sky {
        Err(Refusal::NoSky)
    } else if is_day(place.sky_darken) {
        Err(Refusal::Day)
    } else if place.monsters {
        Err(Refusal::Monsters)
    } else {
        Ok(())
    }
}

/// Whether a sleeper in the bag sleeps on.
pub fn sleeps_on(ground: bool, sky_darken: i32) -> bool {
    ground && !is_day(sky_darken)
}

pub fn is_day(sky_darken: i32) -> bool {
    sky_darken < DARK
}

/// Dimensions with a surface: the original asks for that, not for light from the sky, which the End
/// has nowadays.
pub fn has_surface(skybox: &str, ceiling: bool) -> bool {
    skybox == "overworld" && !ceiling
}

/// Whether a block with these boxes is solid enough to lie on. The original knew one box a block.
pub fn is_solid(boxes: &[[f64; 6]]) -> bool {
    !boxes.is_empty()
        && (0..3).all(|axis| {
            let low = boxes.iter().map(|b| b[axis]).fold(f64::MAX, f64::min);
            let high = boxes.iter().map(|b| b[axis + 3]).fold(f64::MIN, f64::max);
            high - low >= SOLID
        })
}

/// Where a monster keeps the player awake whose feet are in `feet`. Not around the middle of the
/// block, as in the original.
pub fn near(feet: [i32; 3]) -> [[f64; 3]; 2] {
    let at = feet.map(f64::from);
    [
        std::array::from_fn(|i| at[i] - NEAR[i]),
        std::array::from_fn(|i| at[i] + NEAR[i]),
    ]
}

/// Whether an enemy of this kind counts: the original's `EntityMob`. These others are enemies of
/// another class.
pub fn is_monster(kind: &str, enemy: bool) -> bool {
    const OTHERS: [&str; 7] = [
        "minecraft:slime",
        "minecraft:magma_cube",
        "minecraft:ghast",
        "minecraft:phantom",
        "minecraft:shulker",
        "minecraft:hoglin",
        "minecraft:ender_dragon",
    ];
    enemy && !OTHERS.contains(&kind)
}

/// What the worn bag does in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Nothing,
    /// The player lies down, if the place allows it.
    LieDown,
    /// The sleep in it is over: all goes back.
    GetUp,
}

pub fn turn(alive: bool, sleeping: bool, slept_in: bool) -> Turn {
    match (alive && !sleeping, slept_in) {
        (false, _) => Turn::Nothing,
        (true, true) => Turn::GetUp,
        (true, false) => Turn::LieDown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: Place = Place {
        free: true,
        ground: true,
        sky: true,
        sky_darken: 11,
        monsters: false,
    };

    #[test]
    fn the_first_reason_counts() {
        let mut place = GOOD;
        assert_eq!(may_sleep(place), Ok(()));
        place.monsters = true;
        assert_eq!(may_sleep(place), Err(Refusal::Monsters));
        place.sky_darken = 3;
        assert_eq!(may_sleep(place), Err(Refusal::Day));
        place.sky = false;
        assert_eq!(may_sleep(place), Err(Refusal::NoSky));
        place.ground = false;
        assert_eq!(may_sleep(place), Err(Refusal::Ground));
        let buried = Place {
            free: false,
            ..GOOD
        };
        assert_eq!(may_sleep(buried), Err(Refusal::Ground));
    }

    #[test]
    fn a_thunderstorm_is_dark_enough() {
        assert!(!is_day(4));
        assert!(is_day(0));
    }

    #[test]
    fn half_a_block_is_solid_and_a_post_is_not() {
        assert!(is_solid(&[[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]));
        assert!(is_solid(&[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]));
        assert!(!is_solid(&[[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]]));
        assert!(!is_solid(&[[0.375, 0.0, 0.375, 0.625, 1.5, 0.625]]));
        assert!(!is_solid(&[]));
        // Stairs are two boxes.
        let stairs = [
            [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
            [0.5, 0.5, 0.0, 1.0, 1.0, 1.0],
        ];
        assert!(is_solid(&stairs));
    }

    #[test]
    fn only_lands_with_a_surface() {
        assert!(has_surface("overworld", false));
        assert!(!has_surface("none", true));
        assert!(!has_surface("end", false));
    }

    #[test]
    fn slimes_let_sleep() {
        assert!(is_monster("minecraft:zombie", true));
        assert!(!is_monster("minecraft:slime", true));
        assert!(!is_monster("minecraft:cow", false));
    }

    #[test]
    fn the_box_is_from_the_corner_of_the_block() {
        assert_eq!(near([10, 64, -3]), [[2.0, 59.0, -11.0], [18.0, 69.0, 5.0]]);
    }

    #[test]
    fn a_sleeper_is_left_alone() {
        assert_eq!(turn(true, true, true), Turn::Nothing);
        assert_eq!(turn(false, false, true), Turn::Nothing);
        assert_eq!(turn(true, false, true), Turn::GetUp);
        assert_eq!(turn(true, false, false), Turn::LieDown);
    }

    #[test]
    fn day_and_a_lost_ground_wake() {
        assert!(sleeps_on(true, 11));
        assert!(!sleeps_on(true, 0));
        assert!(!sleeps_on(false, 11));
    }
}
