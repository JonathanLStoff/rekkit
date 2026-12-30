//! Where the squid, the mooshroom and the snow golem put their blocks (`SquidBehavior`,
//! `MooshroomBehavior`, `SnowmanBehavior`).

pub const WATER: &str = "minecraft:water";
pub const MUSHROOM: &str = "minecraft:brown_mushroom";
pub const SNOW: &str = "minecraft:snow";
/// Snow lies one to this many layers high.
pub const LAYERS: i32 = 4;

/// The square of 3 by 3 around a trophy, on its own level.
pub fn around([x, y, z]: [i32; 3]) -> [[i32; 3]; 9] {
    std::array::from_fn(|i| {
        let i = i as i32;
        [x + i / 3 - 1, y, z + i % 3 - 1]
    })
}

/// The original's mushrooms bear less light than this, that of the sky counted as by day, except on
/// the ground they like; today's stand anywhere.
const TOO_BRIGHT: i32 = 13;
/// Mycelium and podzol, as the game now lists them.
pub const MUSHROOMS_LIKE: &str = "minecraft:overrides_mushroom_light_requirement";

/// Whether a mushroom may be put where there is this light, `liked` telling of the ground.
pub fn mushroom_bears(light: i32, liked: bool) -> bool {
    liked || light < TOO_BRIGHT
}

/// The cell one block above a player's feet.
pub fn head([x, y, z]: [f64; 3]) -> [i32; 3] {
    [x, y + 1.0, z].map(|v| v.floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_square_has_the_trophy_in_its_middle() {
        let cells = around([10, 64, -3]);
        assert_eq!(cells[0], [9, 64, -4]);
        assert_eq!(cells[4], [10, 64, -3]);
        assert_eq!(cells[8], [11, 64, -2]);
    }

    #[test]
    fn mushrooms_need_the_dark_or_their_own_ground() {
        assert!(mushroom_bears(12, false));
        assert!(!mushroom_bears(13, false));
        assert!(mushroom_bears(15, true));
    }

    #[test]
    fn the_head_is_in_the_upper_cell() {
        assert_eq!(head([0.5, 100.0, -1.5]), [0, 101, -2]);
        assert_eq!(head([-0.5, 100.4, 0.0]), [-1, 101, 0]);
    }
}
