//! The six crystal clusters: the side they hang on, and the vis they give to the aura.

use rekkit_core::side::Direction;

pub const BLOCKS: [&str; 6] = [
    "thaumrust_3:air_crystal_cluster",
    "thaumrust_3:fire_crystal_cluster",
    "thaumrust_3:water_crystal_cluster",
    "thaumrust_3:earth_crystal_cluster",
    "thaumrust_3:vis_crystal_cluster",
    "thaumrust_3:mixed_crystal_cluster",
];

/// The state property with the side a cluster points to, away from the block it hangs on.
pub const FACING: &str = "facing";

/// Ticks between two gifts. The original waits 300 seconds of real time.
pub const PERIOD: i32 = 6000;
/// The vis of one gift.
pub const GIFT: i32 = 1;
/// Only a node below its base level times this gets a gift.
pub const LIMIT: f32 = 1.1;

/// The value of [`FACING`] for a side.
pub fn facing_name(facing: Direction) -> &'static str {
    match facing {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

pub fn facing_from_name(name: &str) -> Option<Direction> {
    let mut sides = Direction::ALL.into_iter();
    sides.find(|side| facing_name(*side) == name)
}

/// The block that a cluster at `pos` hangs on. Its side `facing` must be solid.
pub fn support(pos: [i32; 3], facing: Direction) -> [i32; 3] {
    let step = facing.offset();
    std::array::from_fn(|axis| pos[axis] - step[axis])
}

/// Where a cluster gives its vis: the middle of its block.
pub fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|at| f64::from(at) + 0.5)
}

/// The tick of a new or just loaded cluster's first gift; `random` is in `0..PERIOD`. Like the original, it
/// is not saved. It is the low half of the game time, which is enough to compare times this close.
pub fn first_gift(now: i64, random: i32) -> i32 {
    (now as i32).wrapping_add(random)
}

/// The tick of the gift after this one if a gift is due now, whether or not a node takes it.
pub fn next_gift(now: i64, due: i32) -> Option<i32> {
    let now = now as i32;
    (now.wrapping_sub(due) >= 0).then(|| now.wrapping_add(PERIOD))
}

/// A cluster sparkles at one display tick in this many.
pub const SPARKLE_ODDS: i32 = 6;
/// The ticks its sparkle shows each of its sprites.
pub const SPARKLE_FRAME_TICKS: i32 = 3;
/// How many colours the mixed cluster and the crystal core pick from.
pub const SPARKLE_KINDS: i32 = 5;

/// The colour number of a cluster's sparkle, by its place in [`BLOCKS`]; None for the mixed one, which takes any.
pub fn sparkle_kind(cluster: usize) -> Option<i32> {
    [1, 4, 2, 3, 0].get(cluster).copied()
}

/// Where in the block at `pos` a sparkle shows, by three draws of 0 to 1. `rise` is how far up the crystal floats.
pub fn sparkle_at(pos: [i32; 3], rise: f32, draws: [f32; 3]) -> [f64; 3] {
    let lift = [0.0, rise, 0.0];
    std::array::from_fn(|i| f64::from(pos[i]) + f64::from(0.2 + lift[i] + draws[i] * 0.6))
}

/// The colour of a sparkle of this number, by three draws of 0 to 1.
pub fn sparkle_color(kind: i32, [r, g, b]: [f32; 3]) -> [f32; 3] {
    match kind {
        1 => [0.5 + r * 0.3, 0.5 + g * 0.3, 0.2],
        2 => [0.2, 0.2, 0.7 + b * 0.3],
        3 => [0.2, 0.7 + g * 0.3, 0.2],
        4 => [0.7 + r * 0.3, 0.2, 0.2],
        _ => [0.75 + r * 0.25, 0.25 + g * 0.25, 0.75 + b * 0.25],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aura::node::{AuraNodes, NodeType};

    const POS: [i32; 3] = [5, 60, -3];

    /// The ticks after `start` at which a cluster gives, in `ticks` ticks.
    fn gifts(start: i64, random: i32, ticks: i64) -> Vec<i64> {
        let mut due = first_gift(start, random);
        let mut given = Vec::new();
        for tick in 0..ticks {
            if let Some(next) = next_gift(start + tick, due) {
                due = next;
                given.push(tick);
            }
        }
        given
    }

    fn give(nodes: &mut AuraNodes) -> bool {
        nodes.give_vis(centre(POS), GIFT, Some(LIMIT), |_, _| true)
    }

    #[test]
    fn it_hangs_on_the_block_behind_it() {
        assert_eq!(support(POS, Direction::Up), [5, 59, -3]);
        assert_eq!(support(POS, Direction::Down), [5, 61, -3]);
        assert_eq!(support(POS, Direction::North), [5, 60, -2]);
        assert_eq!(support(POS, Direction::South), [5, 60, -4]);
        assert_eq!(support(POS, Direction::West), [6, 60, -3]);
        assert_eq!(support(POS, Direction::East), [4, 60, -3]);
    }

    #[test]
    fn each_cluster_sparkles_in_its_own_colour() {
        let of = |name: &str| {
            let id = format!("thaumrust_3:{name}_crystal_cluster");
            sparkle_kind(BLOCKS.iter().position(|block| *block == id).unwrap())
        };
        let color = |name| sparkle_color(of(name).unwrap(), [0.0; 3]);
        assert_eq!(color("air"), [0.5, 0.5, 0.2]);
        assert_eq!(color("fire"), [0.7, 0.2, 0.2]);
        assert_eq!(color("water"), [0.2, 0.2, 0.7]);
        assert_eq!(color("earth"), [0.2, 0.7, 0.2]);
        assert_eq!(color("vis"), [0.75, 0.25, 0.75]);
        assert_eq!(of("mixed"), None);
    }

    #[test]
    fn a_sparkle_shows_within_the_crystal_and_rises_with_it() {
        let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5);
        assert!(near(sparkle_at(POS, 0.0, [0.0; 3]), [5.2, 60.2, -2.8]));
        assert!(near(sparkle_at(POS, 0.0, [1.0; 3]), [5.8, 60.8, -2.2]));
        assert!(near(sparkle_at(POS, 1.0, [0.0; 3]), [5.2, 61.2, -2.8]));
    }

    #[test]
    fn sides_go_by_name() {
        for side in Direction::ALL {
            assert_eq!(facing_from_name(facing_name(side)), Some(side));
        }
        assert_eq!(facing_from_name("sideways"), None);
    }

    #[test]
    fn it_gives_every_6000_ticks_after_a_random_first_part() {
        assert_eq!(gifts(1000, 0, 12_001), [0, 6000, 12_000]);
        assert_eq!(gifts(1000, 5999, 12_000), [5999, 11_999]);
    }

    #[test]
    fn a_long_played_world_changes_nothing() {
        for start in [i64::from(i32::MAX) - 3000, i64::from(u32::MAX) - 3000] {
            assert_eq!(gifts(start, 2500, 12_000), [2500, 8500]);
        }
    }

    #[test]
    fn a_node_is_fed_up_to_110_percent_of_its_base() {
        let mut nodes = AuraNodes::new();
        let key = nodes.register(60, NodeType::Pure, centre(POS));
        let taken = (0..10).filter(|_| give(&mut nodes)).count();
        assert_eq!(taken, 6);
        assert_eq!(nodes.get(key).unwrap().level, 66);
    }

    #[test]
    fn the_lowest_node_in_reach_is_fed() {
        let mut nodes = AuraNodes::new();
        let [x, y, z] = centre(POS);
        let near = nodes.register(42, NodeType::Pure, [x + 1.0, y, z]);
        let low = nodes.register(40, NodeType::Pure, [x - 9.0, y, z]);
        // Reaches 2 blocks only.
        let small = nodes.register(8, NodeType::Pure, [x, y, z + 5.0]);
        assert!(give(&mut nodes));
        let level = |key| nodes.get(key).unwrap().level;
        assert_eq!([near, low, small].map(level), [42, 41, 8]);
    }
}
