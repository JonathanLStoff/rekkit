//! The Shovel of the Earthmover: the 3x3 it digs and lays, and which blocks it can lay
//! (`ItemElementalShovel`).

pub const SHOVEL: &str = "thaumrust_3:shovel_of_the_earthmover";

/// The block tag of everything a shovel is good for.
pub const DIGS: &str = "minecraft:mineable/shovel";

/// The trail of the drops on their way to the player.
pub const TRAIL: i16 = 3;

/// The wear of each block dug beside the one struck, and of each block laid.
pub const WEAR: i32 = 1;

/// The colour of the sparkles on a block laid.
pub const SPARKLE: i8 = 3;
pub const SPARKLES: i8 = 4;
pub const VOLUME: f32 = 0.6;

const GRASS: &str = "minecraft:grass_block";
const DIRT: &str = "minecraft:dirt";

/// Properties the game works out itself; in the original they were no metadata.
const COMPUTED: [&str; 3] = ["distance", "snowy", "waterlogged"];
/// The sides a fence, wall or pane joins; on a vine they say where it hangs instead.
const SIDES: [&str; 5] = ["north", "south", "east", "west", "up"];

/// `roll` is in 0..1.
pub fn pitch(roll: f32) -> f32 {
    0.9 + roll * 0.2
}

/// The horizontal 3x3 around `middle`, in the original's order.
fn square([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(move |xx| (-1..=1).map(move |zz| [x + xx, y, z + zz]))
}

/// Whether the blocks around the one struck go too. The original digs them in `onBlockDestroyed`, which the game
/// calls only for players not in creative.
pub fn digs_around(sneaking: bool, creative: bool) -> bool {
    !sneaking && !creative
}

/// The places dug along with the one struck.
pub fn beside(struck: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    square(struck).filter(move |place| *place != struck)
}

/// The places laid against the side `face` of the block clicked: always flat, also against a wall.
pub fn against(clicked: [i32; 3], face: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    square(std::array::from_fn(|axis| clicked[axis] + face[axis]))
}

/// The id and the properties of a state as the game writes it, `id[key=value,..]`.
fn parts(state: &str) -> (&str, Vec<(&str, &str)>) {
    let (id, properties) = state.split_once('[').unwrap_or((state, ""));
    let properties = properties.trim_end_matches(']').split(',');
    (
        id,
        properties.filter_map(|pair| pair.split_once('=')).collect(),
    )
}

/// Whether an item of the block is the block clicked. The original compared the item's damage with the block's
/// metadata, so a turned log or a chest that faces another way is not laid. Nor is half a door or a bed, which
/// had items of their own. `replaceable`: the clicked block gives way to others, as a vine does.
pub fn is_plain(clicked: &str, default: &str, replaceable: bool) -> bool {
    let ((id, clicked), (default_id, default)) = (parts(clicked), parts(default));
    let halved = clicked.iter().any(|&pair| {
        matches!(
            pair,
            ("half", "lower" | "upper") | ("part", "head" | "foot")
        )
    });
    let skipped = |key: &str| COMPUTED.contains(&key) || (!replaceable && SIDES.contains(&key));
    let same = clicked
        .iter()
        .filter(|(key, _)| !skipped(key))
        .all(|pair| default.contains(pair));
    id == default_id && !halved && same
}

/// Whether a block that gives way at all does so in this state: not a full block of snow layers.
pub fn gives_way(state: &str) -> bool {
    !parts(state).1.contains(&("layers", "8"))
}

/// The blocks laid for one clicked, the first the player has: dirt also goes for grass.
pub fn choices(clicked: &str) -> impl Iterator<Item = &str> {
    std::iter::once(clicked).chain((clicked == GRASS).then_some(DIRT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_digs_the_eight_around_the_block_struck() {
        let places: Vec<_> = beside([10, 5, -3]).collect();
        assert_eq!(places.len(), 8);
        assert_eq!((places[0], places[7]), ([9, 5, -4], [11, 5, -2]));
        assert!(places.iter().all(|place| place[1] == 5));
        assert!(!places.contains(&[10, 5, -3]));
    }

    #[test]
    fn sneaking_or_in_creative_only_the_block_struck_goes() {
        assert!(digs_around(false, false));
        assert!(!digs_around(true, false));
        assert!(!digs_around(false, true));
        assert!(!digs_around(true, true));
    }

    #[test]
    fn it_lays_flat_against_every_side() {
        let up: Vec<_> = against([0, 0, 0], [0, 1, 0]).collect();
        assert_eq!(up.len(), 9);
        assert!(up.iter().all(|place| place[1] == 1));
        let east: Vec<_> = against([0, 0, 0], [1, 0, 0]).collect();
        assert_eq!((east[0], east[8]), ([0, 0, -1], [2, 0, 1]));
        // The block clicked is among them, and is only skipped because it does not give way.
        assert!(east.contains(&[0, 0, 0]));
    }

    #[test]
    fn a_block_is_laid_only_as_its_item_gives_it() {
        assert!(is_plain("minecraft:dirt", "minecraft:dirt", false));
        assert!(!is_plain("minecraft:dirt", "minecraft:stone", false));
        let log = "minecraft:oak_log[axis=y]";
        assert!(is_plain(log, log, false));
        assert!(!is_plain("minecraft:oak_log[axis=x]", log, false));
        // A double slab would cost one slab.
        let slab = "minecraft:oak_slab[type=bottom,waterlogged=false]";
        assert!(!is_plain(
            "minecraft:oak_slab[type=double,waterlogged=false]",
            slab,
            false
        ));
        assert!(is_plain(
            "minecraft:oak_slab[type=bottom,waterlogged=true]",
            slab,
            false
        ));
    }

    #[test]
    fn what_the_game_works_out_does_not_count() {
        let grass = "minecraft:grass_block[snowy=false]";
        assert!(is_plain("minecraft:grass_block[snowy=true]", grass, false));
        let fence = "minecraft:oak_fence[east=false,north=false]";
        assert!(is_plain(
            "minecraft:oak_fence[east=true,north=false]",
            fence,
            false
        ));
        let vine = "minecraft:vine[east=false,north=false]";
        assert!(!is_plain(
            "minecraft:vine[east=true,north=false]",
            vine,
            true
        ));
    }

    #[test]
    fn half_a_door_or_bed_is_never_laid() {
        for state in [
            "minecraft:oak_door[half=lower]",
            "minecraft:red_bed[part=foot]",
        ] {
            assert!(!is_plain(state, state, false));
        }
        let stairs = "minecraft:oak_stairs[half=bottom]";
        assert!(is_plain(stairs, stairs, false));
    }

    #[test]
    fn eight_layers_of_snow_stay() {
        assert!(gives_way("minecraft:snow[layers=1]"));
        assert!(gives_way("minecraft:snow[layers=7]"));
        assert!(!gives_way("minecraft:snow[layers=8]"));
        assert!(gives_way("minecraft:air"));
    }

    #[test]
    fn only_grass_takes_dirt_too() {
        assert_eq!(choices(GRASS).collect::<Vec<_>>(), [GRASS, DIRT]);
        assert_eq!(choices(DIRT).collect::<Vec<_>>(), [DIRT]);
    }

    #[test]
    fn the_pitch_stays_in_the_originals_range() {
        assert_eq!(pitch(0.0), 0.9);
        assert!((pitch(1.0) - 1.1).abs() < 1e-6);
    }
}
