//! The donation station (`BlockDonationStation`): the piggy that is drawn of it (`ModelPiggy`), and
//! the chests it may lie in.

/// Its weight in a chest; it is always one.
pub const WEIGHT: u32 = 2;

/// The original's `dungeonChest` and `mineshaftCorridor`.
const CHESTS: [&str; 2] = [
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/abandoned_mineshaft",
];

/// Whether one is in the chest whose loot table is `table`.
pub fn is_loot(table: &str, enabled: bool) -> bool {
    enabled && CHESTS.contains(&table)
}

/// The degrees the piggy is turned by about y, in its upside-down world.
pub fn turn(facing: &str) -> f32 {
    match facing {
        "north" => -180.0,
        "west" => 90.0,
        "east" => -90.0,
        _ => 0.0,
    }
}

/// A box of the model, in pixels, and its turns about x, y and z in radians.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    pub pivot: [f32; 3],
    pub turn: [f32; 3],
}

const fn part(
    at: [f32; 3],
    size: [f32; 3],
    offset: [f32; 2],
    pivot: [f32; 3],
    turn: [f32; 3],
) -> Part {
    Part {
        at,
        size,
        offset,
        pivot,
        turn,
    }
}

/// Its texture's width and height.
pub const TEXTURE: f32 = 64.0;

const LEG: [f32; 3] = [3.0, 5.0, 3.0];
const STANDS: [f32; 3] = [-1.5, 0.0, -1.5];
const NECK: [f32; 3] = [0.0, 4.0, -5.0];
const EAR: [f32; 3] = [3.0, 3.0, 1.0];

/// Body, head, snout, ears, legs, tail.
#[rustfmt::skip]
pub const PIGGY: [Part; 10] = [
    part([-5.0, 2.0, -5.0], [10.0, 10.0, 11.0], [0.0, 0.0], [0.0; 3], [0.0; 3]),
    part([-3.5, -2.0, -3.0], [7.0, 7.0, 3.0], [0.0, 21.0], NECK, [0.0; 3]),
    part([-2.0, 0.0, -4.0], [4.0, 4.0, 1.0], [0.0, 31.0], NECK, [0.0; 3]),
    part([0.0, -5.0, 0.0], EAR, [0.0, 40.0], NECK, [0.436_332_3, -0.052_359_9, 0.610_865_2]),
    part([-3.0, -5.0, 0.0], EAR, [0.0, 36.0], NECK, [0.436_332_3, -0.052_359_9, -0.610_865_2]),
    part(STANDS, LEG, [20.0, 45.0], [-3.0, 11.0, 3.0], [0.0, 0.0, 0.122_173]),
    part(STANDS, LEG, [20.0, 21.0], [-3.0, 11.0, -3.0], [0.0, 0.0, 0.122_173]),
    part(STANDS, LEG, [20.0, 29.0], [3.0, 11.0, -3.0], [0.0, 0.0, -0.226_892_8]),
    part(STANDS, LEG, [20.0, 37.0], [3.0, 11.0, 3.0], [0.0, 0.0, -0.174_532_9]),
    part([-0.5, 0.0, 0.0], [1.0, 3.0, 2.0], [0.0, 44.0], [0.0, 1.0, 5.0], [0.0, 0.261_799_4, 0.226_892_8]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lies_in_dungeons_and_mineshafts_when_switched_on() {
        assert!(CHESTS.iter().all(|table| is_loot(table, true)));
        assert!(!is_loot(CHESTS[0], false));
        assert!(!is_loot("minecraft:chests/desert_pyramid", true));
    }

    #[test]
    fn stands_on_the_ground() {
        // The model's ground is 16 below its top; a turned leg reaches a little less far.
        for leg in &PIGGY[5..9] {
            assert_eq!(leg.pivot[1] + leg.size[1], 16.0);
        }
    }

    #[test]
    fn opposite_ways_are_half_a_turn_apart() {
        assert_eq!((turn("north") - turn("south")).abs(), 180.0);
        assert_eq!((turn("west") - turn("east")).abs(), 180.0);
    }
}
