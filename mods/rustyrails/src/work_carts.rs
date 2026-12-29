//! The track relayer and undercutter carts: what each replaces, with what, and when nothing happens.
//! Names only (block and item names as they are here); the engine work is in `hooks/src/glue/work_carts.rs`.
//! Sources: `EntityCartTrackRelayer#replace`, `#placeNewTrack`, `EntityCartUndercutter#replaceWith`,
//! `#isValidBallast`, `BallastRegistry` (only gravel, meta 0), `MaintanceCartBase` (speed cap, blink).

/// The fastest a maintenance cart may go on its own (`MaintanceCartBase`).
pub const SPEED_CAP: f64 = 0.1;
/// Ticks the light stays on after a block changes.
pub const BLINK_TICKS: u32 = 3;

/// Relayer pattern: slot 0 is the track to find, slot 1 the track it places.
pub const RELAYER_PATTERN: usize = 2;
/// Relayer stock: the track it places (`this.a(0)`).
pub const RELAYER_STOCK: usize = 1;
/// Undercutter pattern: 0 and 1 are the blocks under the track, 2 and 3 the blocks beside it on each side,
/// 4 and 5 are what the stock under and beside accept (`stockItems(4, 0)`, `stockItems(5, 1)`).
pub const UNDERCUTTER_PATTERN: usize = 6;
/// Undercutter stock: 0 for the block under, 1 for the blocks beside (`SLOT_STOCK_UNDER`, `SLOT_STOCK_SIDE`).
pub const UNDERCUTTER_STOCK: usize = 2;
pub const STOCK_UNDER: usize = 0;
pub const STOCK_SIDE: usize = 1;

pub const BEDROCK: &str = "minecraft:bedrock";
pub const DIRT: &str = "minecraft:dirt";
pub const GRASS: &str = "minecraft:grass";
pub const GRAVEL: &str = "minecraft:gravel";
pub const SAND: &str = "minecraft:sand";

/// The block a track item places: a vanilla rail item is its block, a RustyRails track block is its own name,
/// and `rustyrails:<track>_rail` places `rustyrails:<track>_track` when that track exists. None for anything else.
pub fn track_block(item: &str) -> Option<String> {
    if matches!(
        item,
        "minecraft:rail"
            | "minecraft:powered_rail"
            | "minecraft:detector_rail"
            | "minecraft:activator_rail"
    ) {
        return Some(item.to_string());
    }
    if let Some(name) = item
        .strip_prefix("rustyrails:")
        .and_then(|n| n.strip_suffix("_track"))
    {
        return crate::track::find(name).map(|_| item.to_string());
    }
    let name = item.strip_prefix("rustyrails:")?.strip_suffix("_rail")?;
    crate::track::find(name).map(|_| format!("rustyrails:{name}_track"))
}

/// Whether the relayer replaces the track it is over: the pattern's track block is the track, and stock is in.
pub fn relay_matches(pattern_block: Option<&str>, current: &str, stock: bool) -> bool {
    stock && pattern_block == Some(current)
}

/// Whether a stock item is a ballast: `BallastRegistry` holds only gravel (meta 0).
pub fn is_ballast(item: &str) -> bool {
    item == GRAVEL
}

/// Whether a stock item may be placed as an undercutter's block (`isValidBallast`): a block item that is opaque
/// or a fence post, and not on the excluded list (`EXCLUDED_BLOCKS`, bedrock).
pub fn valid_ballast(excluded: bool, block_item: bool, opaque: bool, post: bool) -> bool {
    !excluded && ((block_item && opaque) || post)
}

/// Whether a stock item is a rustyrails post (`ItemPost`): `rustyrails:<color>_metal_post` and the other posts.
pub fn is_post(item: &str) -> bool {
    item.starts_with("rustyrails:") && item.ends_with("_post")
}

/// Whether the pattern block matches the block being cut: the same block, or grass in the pattern over dirt.
pub fn exist_matches(exist: &str, current: &str) -> bool {
    exist == current || (exist == GRASS && current == DIRT)
}

/// A ballast only goes where the block below is open (`replaceWith`): not solid, and not a block that falls
/// (`akx`, read as the falling sand and gravel). `below_solid` is the engine's solidity of the block below.
/// Not a ballast: goes anywhere.
pub fn ballast_fits(ballast: bool, below: &str, below_solid: bool) -> bool {
    !ballast || (!below_solid && below != SAND && below != GRAVEL)
}

/// Whether the undercutter replaces a block with its stock. `exist` is None when the pattern slot is empty.
pub fn undercut_replaces(
    exist: Option<&str>,
    current: &str,
    stock_valid: bool,
    ballast_ok: bool,
) -> bool {
    stock_valid && ballast_ok && exist.is_some_and(|exist| exist_matches(exist, current))
}

/// The two blocks beside the track, as (dx, dz) pairs, for a track that runs east-west or north-south (`replaceSide`).
/// None for a curve, slope or other shape: the sides are not cut.
pub fn side_offsets(east_west: bool, north_south: bool) -> Option<[[i32; 2]; 2]> {
    if east_west {
        Some([[0, 1], [0, -1]])
    } else if north_south {
        Some([[1, 0], [-1, 0]])
    } else {
        None
    }
}
