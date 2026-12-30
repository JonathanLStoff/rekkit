//! The silverwood (`WorldGenSilverwoodTrees`, `ThaumcraftWorldGenerator#generateSilverwood`).
//!
//! Its algorithm is the greatwood's, so a sapling's tree is [`grow`] with [`SILVERWOOD`].
//! [`generate_silverwood`] adds what only world generation does: a pure node in the trunk and shimmerleaf around it.
//! Whether a chunk tries one is [`chunk_tree`](super::tree_shape::chunk_tree)'s to say.

use std::collections::BTreeSet;

use rekkit_core::util::XorShift64;

use super::nodes::NewNode;
use super::tree_shape::{Here, Tree, TreeShape, grow};
use crate::aura::node::NodeType;

type Pos = [i32; 3];

pub const SILVERWOOD: TreeShape = TreeShape {
    trunk: 1,
    height: 5,
    branch_slope: -0.3,
    tiers: &[1.0, 1.0, 1.0],
};

/// The node of a generated silverwood is this far above its lowest log.
const NODE_HEIGHT: i32 = 1;
const FLOWER_TRIES: usize = 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedSilverwood {
    pub tree: Tree,
    pub node: NewNode,
    pub shimmerleaf: Vec<Pos>,
}

/// A silverwood of world generation, or `None` where it cannot stand. `flower_ground` is whether a
/// place holds grass or sand: dirt carries the tree but no flowers, so [`Here::Soil`] cannot tell.
pub fn generate_silverwood(
    rng: &mut XorShift64,
    base: Pos,
    here: impl Fn(Pos) -> Here,
    flower_ground: impl Fn(Pos) -> bool,
) -> Option<GeneratedSilverwood> {
    let tree = grow(&SILVERWOOD, rng.next_u64(), base, &here)?;
    let [x, y, z] = base;
    let node = NewNode {
        pos: [x, y + NODE_HEIGHT, z],
        level: 200 + rng.below(200) as u16,
        kind: NodeType::Pure,
        totem: None,
    };
    let logs = tree.logs.iter().map(|(at, _)| at);
    let grown: BTreeSet<Pos> = logs.chain(&tree.leaves).copied().collect();
    let free = |at| !grown.contains(&at) && here(at) == Here::Free;
    let shimmerleaf = flower_patch(rng, base, free, flower_ground);
    Some(GeneratedSilverwood {
        tree,
        node,
        shimmerleaf,
    })
}

/// Where the flowers of a patch stand (`WorldGenCustomFlowers`): of 18 tries, up to 7 blocks to the
/// side and 3 up or down, those in the air over grass or sand.
pub fn flower_patch(
    rng: &mut XorShift64,
    [x, y, z]: Pos,
    free: impl Fn(Pos) -> bool,
    flower_ground: impl Fn(Pos) -> bool,
) -> Vec<Pos> {
    let mut flowers = BTreeSet::new();
    for _ in 0..FLOWER_TRIES {
        let mut around = |reach| rng.below(reach) as i32 - rng.below(reach) as i32;
        let at = [x + around(8), y + around(4), z + around(8)];
        if free(at) && flower_ground([at[0], at[1] - 1, at[2]]) {
            flowers.insert(at);
        }
    }
    flowers.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Pos = [100, 64, -40];

    fn meadow([_, y, _]: Pos) -> Here {
        if y < BASE[1] { Here::Soil } else { Here::Free }
    }

    fn grass([_, y, _]: Pos) -> bool {
        y == BASE[1] - 1
    }

    fn up(y: i32) -> Pos {
        [BASE[0], BASE[1] + y, BASE[2]]
    }

    /// The meadow with one other block on the trunk's column, `y` above the base.
    fn meadow_with(y: i32, block: Here) -> impl Fn(Pos) -> Here {
        move |pos| if pos == up(y) { block } else { meadow(pos) }
    }

    fn silverwood(seed: u64, here: impl Fn(Pos) -> Here) -> Option<Tree> {
        grow(&SILVERWOOD, seed, BASE, here)
    }

    /// How high the logs reach from the base without a gap.
    fn trunk_height(tree: &Tree) -> i32 {
        let logs: BTreeSet<Pos> = tree.logs.iter().map(|(at, _)| *at).collect();
        (0..).take_while(|y| logs.contains(&up(*y))).count() as i32
    }

    #[test]
    fn the_numbers_of_a_silverwood() {
        assert_eq!(SILVERWOOD.trunk, 1);
        assert_eq!(SILVERWOOD.height, 5);
        assert_eq!(SILVERWOOD.branch_slope, -0.3);
        assert_eq!(SILVERWOOD.tiers, [1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_single_trunk_of_three_equal_tiers() {
        let mut heights = BTreeSet::new();
        for seed in 0..400 {
            let tree = silverwood(seed, meadow).unwrap();
            heights.insert(trunk_height(&tree));
            let top = tree.logs.iter().map(|(at, _)| at[1] - BASE[1]).max();
            assert!(top.unwrap() <= 15, "seed {seed}: a log {top:?} up");
            let lowest = tree.logs.iter().filter(|(at, _)| at[1] == BASE[1]);
            assert_eq!(lowest.count(), 1);
        }
        // Three tiers of 3 to 5 and the lowest log.
        assert_eq!(heights, BTreeSet::from([10, 13, 16]));
    }

    #[test]
    fn it_needs_soil() {
        for ground in [Here::Other, Here::Free, Here::Log, Here::Leaves] {
            assert_eq!(silverwood(1, meadow_with(-1, ground)), None);
        }
    }

    #[test]
    fn a_block_over_the_trunk_shortens_or_refuses() {
        let heights = |free| -> BTreeSet<Option<i32>> {
            (0..100)
                .map(|seed| {
                    let tree = silverwood(seed, meadow_with(free, Here::Other));
                    tree.as_ref().map(trunk_height)
                })
                .collect()
        };
        for free in 0..5 {
            assert_eq!(heights(free), BTreeSet::from([None]), "{free} free blocks");
        }
        // Only a tree that rolled the lowest limit, 5, does not look at the sixth block.
        assert_eq!(heights(5), BTreeSet::from([None, Some(10)]));
        assert_eq!(heights(6), BTreeSet::from([Some(10)]));
        assert_eq!(heights(7), BTreeSet::from([Some(10), Some(13)]));
        assert_eq!(heights(8), BTreeSet::from([Some(10), Some(13)]));
    }

    #[test]
    fn a_generated_tree_has_a_pure_node_one_above_the_base() {
        let mut rng = XorShift64::new(5);
        let mut levels = BTreeSet::new();
        for _ in 0..4000 {
            let node = generate_silverwood(&mut rng, BASE, meadow, grass)
                .unwrap()
                .node;
            assert_eq!(node.pos, up(1));
            assert_eq!(node.kind, NodeType::Pure);
            assert_eq!(node.totem, None);
            levels.insert(node.level);
        }
        assert_eq!(levels.first(), Some(&200));
        assert_eq!(levels.last(), Some(&399));
    }

    #[test]
    fn shimmerleaf_stands_on_the_grass_around_the_tree() {
        let mut rng = XorShift64::new(6);
        let mut bare = 0;
        for _ in 0..2000 {
            let grown = generate_silverwood(&mut rng, BASE, meadow, grass).unwrap();
            assert!(grown.shimmerleaf.len() <= FLOWER_TRIES);
            bare += usize::from(grown.shimmerleaf.is_empty());
            for at in grown.shimmerleaf {
                assert_eq!(at[1], BASE[1]);
                assert!((at[0] - BASE[0]).abs() <= 7 && (at[2] - BASE[2]).abs() <= 7);
                assert!(!grown.tree.leaves.contains(&at));
                assert!(grown.tree.logs.iter().all(|(log, _)| *log != at));
            }
        }
        // A try is level with the base one time in four: 0.75^18 is 0.6%.
        assert!((2..=30).contains(&bare), "{bare} of 2000");
    }

    #[test]
    fn a_patch_reaches_seven_to_the_side_and_three_up_and_down() {
        let mut rng = XorShift64::new(7);
        let mut reach = [0; 3];
        for _ in 0..2000 {
            for at in flower_patch(&mut rng, [0; 3], |_| true, |_| true) {
                for axis in 0..3 {
                    reach[axis] = reach[axis].max(at[axis].abs());
                }
            }
        }
        assert_eq!(reach, [7, 3, 7]);
    }

    #[test]
    fn on_dirt_there_is_a_node_but_no_shimmerleaf() {
        let mut rng = XorShift64::new(8);
        for _ in 0..50 {
            let grown = generate_silverwood(&mut rng, BASE, meadow, |_| false).unwrap();
            assert_eq!(grown.shimmerleaf, Vec::<Pos>::new());
            assert_eq!(grown.node.pos, up(1));
        }
    }

    #[test]
    fn a_tree_that_cannot_stand_has_no_node_either() {
        let mut rng = XorShift64::new(9);
        for _ in 0..50 {
            let here = meadow_with(2, Here::Other);
            assert_eq!(generate_silverwood(&mut rng, BASE, here, grass), None);
        }
    }
}
