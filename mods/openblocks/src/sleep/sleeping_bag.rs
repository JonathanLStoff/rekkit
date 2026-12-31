pub const ITEM: &str = "openblocks:sleeping_bag";

const NEAR: [f64; 3] = [8.0, 5.0, 8.0];
const SOLID: f64 = 0.5;
const DARK: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Ground,
    NoSky,
    Day,
    Monsters,
}

impl Refusal {
    pub fn line(self) -> Option<&'static str> {
        match self {
            Self::Ground => Some("openblocks.misc.oh_no_ground"),
            Self::NoSky => None,
            Self::Day => Some("block.minecraft.bed.no_sleep"),
            Self::Monsters => Some("block.minecraft.bed.not_safe"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub free: bool,
    pub ground: bool,
    pub sky: bool,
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

pub fn sleeps_on(ground: bool, sky_darken: i32) -> bool {
    ground && !is_day(sky_darken)
}

pub fn is_day(sky_darken: i32) -> bool {
    sky_darken < DARK
}

pub fn has_surface(skybox: &str, ceiling: bool) -> bool {
    skybox == "overworld" && !ceiling
}

pub fn is_solid(boxes: &[[f64; 6]]) -> bool {
    !boxes.is_empty()
        && (0..3).all(|axis| {
            let low = boxes.iter().map(|b| b[axis]).fold(f64::MAX, f64::min);
            let high = boxes.iter().map(|b| b[axis + 3]).fold(f64::MIN, f64::max);
            high - low >= SOLID
        })
}

pub fn near(feet: [i32; 3]) -> [[f64; 3]; 2] {
    let at = feet.map(f64::from);
    [
        std::array::from_fn(|i| at[i] - NEAR[i]),
        std::array::from_fn(|i| at[i] + NEAR[i]),
    ]
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Nothing,
    LieDown,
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
