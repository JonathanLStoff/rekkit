//! The shape of the magical trees (`WorldGenGreatwoodTrees`, `WorldGenSilverwoodTrees`).
//!
//! Both are the big oak's algorithm with other numbers ([`TreeShape`]), run once for each tier, every tier
//! starting at the top log of the one below. [`grow`] is that algorithm, for a sapling and for world generation
//! alike: it only asks what stands at a place, and answers with the blocks to put.
//! [`generate_greatwood`] adds what only world generation does: one greatwood in eight has spiders.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use rekkit_core::util::XorShift64;

use super::biomes::trees_generate;

type Pos = [i32; 3];

/// A tier's trunk ends at this part of its height limit.
const HEIGHT_ATTENUATION: f64 = 0.618;
const LEAF_DENSITY: f64 = 1.5;
/// How many layers of leaves a leaf node has.
const LEAF_LAYERS: i32 = 4;
/// Under this many free blocks over a trunk column, no tree grows.
const LEAST_FREE: i32 = 6;

/// A chunk has a silverwood in one of this many.
const SILVERWOOD_ODDS: u64 = 100;
/// A chunk without that roll has a greatwood in one of this many.
const GREATWOOD_ODDS: u64 = 20;
/// A generated greatwood has spiders in one of this many.
const SPIDER_ODDS: u64 = 8;
const WEB_TRIES: usize = 50;

/// The numbers in which the two trees differ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeShape {
    /// The trunk is this many blocks wide, to the east and south of the base.
    pub trunk: i32,
    /// The height limit is this and a roll below it.
    pub height: i32,
    /// How far a branch falls towards the trunk for each block out; below 0 it rises.
    pub branch_slope: f64,
    /// How wide each tier is, from the lowest up.
    pub tiers: &'static [f64],
}

pub const GREATWOOD: TreeShape = TreeShape {
    trunk: 2,
    height: 8,
    branch_slope: 0.38,
    tiers: &[1.25, 1.66],
};

/// What stands at a place, as far as a tree cares. A sapling that grows is `Free`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Here {
    Free,
    /// Greatwood or silverwood leaves: a tree grows through them.
    Leaves,
    /// A greatwood or silverwood log.
    Log,
    /// Grass or dirt.
    Soil,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogAxis {
    X,
    Y,
    Z,
}

/// The blocks of a tree, each place once and in the order of the places.
/// Logs replace whatever is there, as the original's do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    pub logs: Vec<(Pos, LogAxis)>,
    pub leaves: Vec<Pos>,
}

/// What a spider tree has besides its wood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spiders {
    /// A cave spider spawner, in the ground under the base.
    pub spawner: Pos,
    /// A chest with dungeon loot, under the spawner.
    pub chest: Pos,
    pub webs: Vec<Pos>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedGreatwood {
    pub tree: Tree,
    pub spiders: Option<Spiders>,
}

/// The tree a new chunk tries to grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkTree {
    Silverwood,
    Greatwood,
}

/// Which tree a new chunk tries, if any. `biome` is the one at the place the tree would stand.
pub fn chunk_tree(rng: &mut XorShift64, flat_world: bool, biome: &str) -> Option<ChunkTree> {
    if flat_world {
        return None;
    }
    let tree = if rng.one_in(SILVERWOOD_ODDS) {
        ChunkTree::Silverwood
    } else if rng.one_in(GREATWOOD_ODDS) {
        ChunkTree::Greatwood
    } else {
        return None;
    };
    trees_generate(biome).then_some(tree)
}

/// Grows a tree with its lowest north-west log at `base`, or `None` where it cannot stand.
/// The same seed in the same place gives the same tree.
pub fn grow(shape: &TreeShape, seed: u64, base: Pos, here: impl Fn(Pos) -> Here) -> Option<Tree> {
    let mut rng = XorShift64::new(spread(seed));
    let rolled = shape.height + rng.below(shape.height.max(0) as u64) as i32;
    let mut site = Site {
        here,
        parts: BTreeMap::new(),
    };
    let limit = site.height_limit(shape.trunk, rolled, base)?;
    let height = ((f64::from(limit) * HEIGHT_ATTENUATION) as i32).min(limit - 1);

    let mut foot = base;
    for &width in shape.tiers {
        let tier = Tier {
            foot,
            limit,
            height,
            width,
            branch_slope: shape.branch_slope,
        };
        let nodes = tier.leaf_nodes(&mut rng, &site);
        for node in &nodes {
            site.put_leaves(node.at);
        }
        site.put_trunk(&tier, shape.trunk);
        for node in &nodes {
            if f64::from(node.branch_y - foot[1]) >= f64::from(limit) * 0.2 {
                site.put_logs([foot[0], node.branch_y, foot[2]], node.at);
            }
        }
        foot[1] += height;
    }

    let mut tree = Tree::default();
    for (at, part) in site.parts {
        match part {
            Part::Log(axis) => tree.logs.push((at, axis)),
            Part::Leaves => tree.leaves.push(at),
        }
    }
    Some(tree)
}

/// A greatwood of world generation, one in eight with spiders. A sapling's is [`grow`] alone.
pub fn generate_greatwood(
    rng: &mut XorShift64,
    base: Pos,
    here: impl Fn(Pos) -> Here,
) -> Option<GeneratedGreatwood> {
    let has_spiders = rng.one_in(SPIDER_ODDS);
    let tree = grow(&GREATWOOD, rng.next_u64(), base, &here)?;
    let spiders = has_spiders.then(|| Spiders {
        spawner: offset(base, [0, -1, 0]),
        chest: offset(base, [0, -2, 0]),
        webs: webs(rng, base, &tree, here),
    });
    Some(GeneratedGreatwood { tree, spiders })
}

/// Fifty tries for a cobweb in the air beside the wood or leaves of a greatwood.
fn webs(rng: &mut XorShift64, base: Pos, tree: &Tree, here: impl Fn(Pos) -> Here) -> Vec<Pos> {
    let grown: BTreeSet<Pos> = tree
        .logs
        .iter()
        .map(|(at, _)| *at)
        .chain(tree.leaves.iter().copied())
        .collect();
    let mut webs = BTreeSet::new();
    for _ in 0..WEB_TRIES {
        let x = rng.below(14) as i32 - 7;
        let y = rng.below(10) as i32;
        let z = rng.below(14) as i32 - 7;
        let at = offset(base, [x, y, z]);
        let free = !grown.contains(&at) && here(at) == Here::Free;
        let touches = SIDES.iter().any(|side| {
            let next = offset(at, *side);
            grown.contains(&next) || matches!(here(next), Here::Leaves | Here::Log)
        });
        if free && touches {
            webs.insert(at);
        }
    }
    webs.into_iter().collect()
}

const SIDES: [Pos; 6] = [
    [0, 0, 1],
    [0, 0, -1],
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
];

fn offset(at: Pos, by: Pos) -> Pos {
    std::array::from_fn(|axis| at[axis] + by[axis])
}

/// Seeds next to each other must not give trees like each other, and xorshift's first draws would.
fn spread(seed: u64) -> u64 {
    let mixed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Log(LogAxis),
    Leaves,
}

/// A ball of leaves, and the height on the trunk at which its branch starts.
struct LeafNode {
    at: Pos,
    branch_y: i32,
}

struct Tier {
    foot: Pos,
    limit: i32,
    height: i32,
    width: f64,
    branch_slope: f64,
}

impl Tier {
    fn leaf_nodes(&self, rng: &mut XorShift64, site: &Site<impl Fn(Pos) -> Here>) -> Vec<LeafNode> {
        let [x, y, z] = self.foot;
        let trunk_top = y + self.height;
        let limit = f64::from(self.limit);
        let tries = (1.382 + (LEAF_DENSITY * limit / 13.0).powi(2)) as i32;
        let highest = self.limit - LEAF_LAYERS;

        let mut nodes = vec![LeafNode {
            at: [x, y + highest, z],
            branch_y: trunk_top,
        }];
        // The original steps the height down once before its first layer, so that a layer has the
        // width of the one above it.
        for layer in (0..=highest).rev() {
            let Some(radius) = self.radius(layer) else {
                continue;
            };
            let node_y = y + layer - 1;
            for _ in 0..tries.max(1) {
                let out = self.width * f64::from(radius) * (f64::from(rng.unit()) + 0.328);
                let angle = f64::from(rng.unit()) * 2.0 * PI;
                let at = [
                    (out * angle.sin() + f64::from(x) + 0.5).floor() as i32,
                    node_y,
                    (out * angle.cos() + f64::from(z) + 0.5).floor() as i32,
                ];
                if site
                    .blocked_after(at, offset(at, [0, LEAF_LAYERS, 0]))
                    .is_some()
                {
                    continue;
                }
                let away = f64::from(at[0] - x).hypot(f64::from(at[2] - z));
                let branch_y = (f64::from(node_y) - away * self.branch_slope).floor() as i32;
                let branch_y = branch_y.min(trunk_top);
                if site.blocked_after([x, branch_y, z], at).is_none() {
                    nodes.push(LeafNode { at, branch_y });
                }
            }
        }
        nodes
    }

    /// How far from the trunk the leaf nodes of a layer are, `None` for the bare part of the trunk.
    fn radius(&self, layer: i32) -> Option<f32> {
        if f64::from(layer) < f64::from(self.limit) * 0.3 {
            return None;
        }
        let half = self.limit as f32 / 2.0;
        let from_middle = (half - layer as f32).abs();
        Some((half * half - from_middle * from_middle).max(0.0).sqrt() * 0.5)
    }
}

/// The world with what has grown so far.
struct Site<F> {
    here: F,
    parts: BTreeMap<Pos, Part>,
}

impl<F: Fn(Pos) -> Here> Site<F> {
    /// Whether a branch or leaves can go through a place.
    fn passes(&self, at: Pos) -> bool {
        match self.parts.get(&at) {
            Some(Part::Log(_)) => false,
            Some(Part::Leaves) => true,
            None => matches!((self.here)(at), Here::Free | Here::Leaves),
        }
    }

    /// The height limit after a look at the ground and the free blocks of every trunk column.
    fn height_limit(&self, trunk: i32, rolled: i32, base: Pos) -> Option<i32> {
        let mut limit = rolled;
        for x in 0..trunk {
            for z in 0..trunk {
                if (self.here)(offset(base, [x, -1, z])) != Here::Soil {
                    return None;
                }
                let column = offset(base, [x, 0, z]);
                match self.blocked_after(column, offset(column, [0, limit - 1, 0])) {
                    Some(free) if free < LEAST_FREE => return None,
                    Some(free) => limit = free,
                    None => {}
                }
            }
        }
        Some(limit)
    }

    /// How many blocks of the line are free before the first that is not, `None` when all are.
    fn blocked_after(&self, from: Pos, to: Pos) -> Option<i32> {
        line(from, to, 0.0)
            .position(|at| !self.passes(at))
            .map(|free| free as i32)
    }

    fn put_leaves(&mut self, [x, y, z]: Pos) {
        for layer in 0..LEAF_LAYERS {
            let radius: i32 = if layer == 0 || layer == LEAF_LAYERS - 1 {
                2
            } else {
                3
            };
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    let away =
                        (f64::from(dx.abs()) + 0.5).powi(2) + (f64::from(dz.abs()) + 0.5).powi(2);
                    let at = [x + dx, y + layer, z + dz];
                    if away <= f64::from(radius * radius) && self.passes(at) {
                        self.parts.insert(at, Part::Leaves);
                    }
                }
            }
        }
    }

    fn put_trunk(&mut self, tier: &Tier, trunk: i32) {
        for x in 0..trunk {
            for z in 0..trunk {
                let from = offset(tier.foot, [x, 0, z]);
                self.put_logs(from, offset(from, [0, tier.height, 0]));
            }
        }
    }

    /// A line of logs, each lying the way it is further from the start.
    fn put_logs(&mut self, from: Pos, to: Pos) {
        for at in line(from, to, 0.5) {
            let x = (at[0] - from[0]).abs();
            let z = (at[2] - from[2]).abs();
            let axis = if x == 0 && z == 0 {
                LogAxis::Y
            } else if x >= z {
                LogAxis::X
            } else {
                LogAxis::Z
            };
            self.parts.insert(at, Part::Log(axis));
        }
    }
}

/// The blocks from one place to another, one for each step along the longest side; none when the two are
/// the same. `round` is added before rounding down: the original looks along a line with 0 and builds with 0.5.
fn line(from: Pos, to: Pos, round: f64) -> impl Iterator<Item = Pos> {
    let by: Pos = std::array::from_fn(|axis| to[axis] - from[axis]);
    let mut longest = 0;
    for axis in 1..3 {
        if by[axis].abs() > by[longest].abs() {
            longest = axis;
        }
    }
    let length = by[longest];
    let steps = if length == 0 { 0 } else { length.abs() + 1 };
    (0..steps).map(move |step| {
        let along = step * length.signum();
        std::array::from_fn(|axis| {
            if axis == longest {
                from[axis] + along
            } else {
                let slope = f64::from(by[axis]) / f64::from(length);
                (f64::from(from[axis]) + f64::from(along) * slope + round).floor() as i32
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Pos = [100, 64, -40];
    const COLUMNS: [[i32; 2]; 4] = [[0, 0], [1, 0], [0, 1], [1, 1]];

    /// A meadow, with grass up to under the base.
    fn meadow([_, y, _]: Pos) -> Here {
        if y < BASE[1] { Here::Soil } else { Here::Free }
    }

    /// The meadow with one other block, `at` counted from the base.
    fn meadow_with(at: Pos, block: Here) -> impl Fn(Pos) -> Here {
        move |pos| {
            if pos == offset(BASE, at) {
                block
            } else {
                meadow(pos)
            }
        }
    }

    fn greatwood(seed: u64, here: impl Fn(Pos) -> Here) -> Option<Tree> {
        grow(&GREATWOOD, seed, BASE, here)
    }

    /// How high the logs reach from the base without a gap, in all four columns. Not all of them are
    /// upright: a branch that starts through another column lays its log down, as in the original.
    fn trunk_height(tree: &Tree) -> i32 {
        let logs: BTreeSet<Pos> = tree.logs.iter().map(|(at, _)| *at).collect();
        (0..)
            .take_while(|y| {
                COLUMNS
                    .iter()
                    .all(|[x, z]| logs.contains(&offset(BASE, [*x, *y, *z])))
            })
            .count() as i32
    }

    fn rng(run: u64) -> XorShift64 {
        XorShift64::new(spread(run))
    }

    #[test]
    fn the_numbers_of_a_greatwood() {
        assert_eq!(GREATWOOD.trunk, 2);
        assert_eq!(GREATWOOD.height, 8);
        assert_eq!(GREATWOOD.branch_slope, 0.38);
        assert_eq!(GREATWOOD.tiers, [1.25, 1.66]);
    }

    #[test]
    fn a_two_wide_trunk_of_two_tiers() {
        let mut heights = BTreeSet::new();
        for seed in 0..400 {
            let tree = greatwood(seed, meadow).unwrap();
            heights.insert(trunk_height(&tree));
            let top = tree.logs.iter().map(|(at, _)| at[1] - BASE[1]).max();
            assert!(top.unwrap() <= 20, "seed {seed}: a log {top:?} up");
            let bottom = tree.logs.iter().map(|(at, _)| at[1]).min();
            assert_eq!(bottom, Some(BASE[1]));
        }
        // Two tiers of 4 to 9 and the lowest log.
        assert_eq!(heights, BTreeSet::from([9, 11, 13, 15, 17, 19]));
    }

    #[test]
    fn the_same_seed_gives_the_same_tree() {
        for seed in 0..20 {
            assert_eq!(greatwood(seed, meadow), greatwood(seed, meadow));
            assert_ne!(greatwood(seed, meadow), greatwood(seed + 1, meadow));
        }
    }

    #[test]
    fn a_tree_is_the_same_wherever_it_stands() {
        let low = [-7, -50, 3];
        for seed in 0..20 {
            let here = |[_, y, _]: Pos| if y < low[1] { Here::Soil } else { Here::Free };
            let there = grow(&GREATWOOD, seed, low, here).unwrap();
            let by = std::array::from_fn(|axis| BASE[axis] - low[axis]);
            let moved = Tree {
                logs: there
                    .logs
                    .iter()
                    .map(|(at, axis)| (offset(*at, by), *axis))
                    .collect(),
                leaves: there.leaves.iter().map(|at| offset(*at, by)).collect(),
            };
            assert_eq!(Some(moved), greatwood(seed, meadow));
        }
    }

    #[test]
    fn all_four_columns_need_soil() {
        for [x, z] in COLUMNS {
            for ground in [Here::Other, Here::Free, Here::Log, Here::Leaves] {
                let here = meadow_with([x, -1, z], ground);
                assert_eq!(greatwood(1, here), None);
            }
        }
        assert!(greatwood(1, meadow_with([2, -1, 0], Here::Other)).is_some());
    }

    #[test]
    fn a_block_over_any_column_shortens_or_refuses() {
        for [x, z] in COLUMNS {
            for seed in 0..30 {
                for y in 0..6 {
                    let here = meadow_with([x, y, z], Here::Other);
                    assert_eq!(greatwood(seed, here), None, "{y} free blocks");
                }
                for (y, height) in [(6, 7), (7, 9), (8, 9)] {
                    let tree = greatwood(seed, meadow_with([x, y, z], Here::Other)).unwrap();
                    assert_eq!(trunk_height(&tree), height, "{y} free blocks");
                }
            }
        }
    }

    #[test]
    fn it_grows_through_magical_leaves() {
        for seed in 0..20 {
            let here = meadow_with([1, 3, 1], Here::Leaves);
            assert_eq!(greatwood(seed, here), greatwood(seed, meadow));
        }
    }

    #[test]
    fn leaves_take_only_free_places() {
        let mut taken = 0;
        for seed in 0..100 {
            let stone = offset(BASE, [3, 9, 0]);
            let open = greatwood(seed, meadow).unwrap();
            taken += usize::from(open.leaves.contains(&stone));
            let tree = greatwood(seed, meadow_with([3, 9, 0], Here::Other)).unwrap();
            assert!(!tree.leaves.contains(&stone));
        }
        assert!(taken > 0);
    }

    #[test]
    fn a_place_holds_one_block_and_branches_lie_both_ways() {
        let mut axes = BTreeSet::new();
        for seed in 0..50 {
            let tree = greatwood(seed, meadow).unwrap();
            let mut places: BTreeSet<Pos> = tree.logs.iter().map(|(at, _)| *at).collect();
            assert!(tree.leaves.iter().all(|at| places.insert(*at)));
            axes.extend(tree.logs.iter().map(|(_, axis)| *axis));
        }
        assert_eq!(axes, BTreeSet::from([LogAxis::X, LogAxis::Y, LogAxis::Z]));
    }

    #[test]
    fn the_upper_tier_is_wider() {
        let reach = |tiers| {
            let shape = TreeShape { tiers, ..GREATWOOD };
            let trees = (0..600).map(|seed| grow(&shape, seed, BASE, meadow).unwrap());
            trees
                .flat_map(|tree| tree.leaves)
                .map(|at| (at[0] - BASE[0]).abs().max((at[2] - BASE[2]).abs()))
                .max()
                .unwrap()
        };
        // The furthest node of the widest layer, and the two blocks its leaves add.
        assert!(reach(&[1.25]) <= 8);
        assert!((9..=10).contains(&reach(&[1.66])));
    }

    #[test]
    fn a_shape_with_one_column_and_three_tiers() {
        let shape = TreeShape {
            trunk: 1,
            height: 5,
            branch_slope: -0.3,
            tiers: &[1.0, 1.0, 1.0],
        };
        for seed in 0..100 {
            let tree = grow(&shape, seed, BASE, meadow).unwrap();
            let logs: BTreeSet<Pos> = tree.logs.iter().map(|(at, _)| *at).collect();
            // Three tiers of at least 3, and the lowest log.
            assert!((0..10).all(|y| logs.contains(&offset(BASE, [0, y, 0]))));
            assert!(!logs.contains(&offset(BASE, [1, 0, 1])));
        }
    }

    #[test]
    fn a_line_goes_along_its_longest_side() {
        let flat: Vec<Pos> = line([0, 0, 0], [-4, 0, 2], 0.0).collect();
        assert_eq!(
            flat,
            [[0, 0, 0], [-1, 0, 0], [-2, 0, 1], [-3, 0, 1], [-4, 0, 2]]
        );
        assert_eq!(line([3, 3, 3], [3, 3, 3], 0.5).count(), 0);
    }

    #[test]
    fn one_generated_tree_in_eight_has_spiders() {
        let spiders = (0..8000)
            .filter(|run| {
                let tree = generate_greatwood(&mut rng(*run), BASE, meadow).unwrap();
                tree.spiders.is_some()
            })
            .count();
        assert!((900..=1100).contains(&spiders), "{spiders} of 8000");
    }

    #[test]
    fn webs_hang_in_the_air_beside_the_tree() {
        let mut found = 0;
        for run in 0..400 {
            let grown = generate_greatwood(&mut rng(run), BASE, meadow).unwrap();
            let Some(spiders) = grown.spiders else {
                continue;
            };
            assert_eq!(spiders.spawner, offset(BASE, [0, -1, 0]));
            assert_eq!(spiders.chest, offset(BASE, [0, -2, 0]));
            assert!(spiders.webs.len() <= WEB_TRIES);
            let mut wood: BTreeSet<Pos> = grown.tree.logs.iter().map(|(at, _)| *at).collect();
            wood.extend(&grown.tree.leaves);
            for web in spiders.webs {
                let from: Pos = std::array::from_fn(|axis| web[axis] - BASE[axis]);
                assert!((-7..=6).contains(&from[0]) && (-7..=6).contains(&from[2]));
                assert!((0..=9).contains(&from[1]));
                assert!(!wood.contains(&web));
                assert!(SIDES.iter().any(|side| wood.contains(&offset(web, *side))));
                found += 1;
            }
        }
        assert!(found > 0);
    }

    #[test]
    fn a_tree_that_cannot_stand_has_no_spiders_either() {
        for run in 0..50 {
            let here = meadow_with([0, 2, 0], Here::Other);
            assert_eq!(generate_greatwood(&mut rng(run), BASE, here), None);
        }
    }

    #[test]
    fn the_trees_of_a_chunk() {
        let mut rng = rng(3);
        let mut count = |flat, biome| {
            let mut trees = [0, 0];
            for _ in 0..100_000 {
                match chunk_tree(&mut rng, flat, biome) {
                    Some(ChunkTree::Silverwood) => trees[0] += 1,
                    Some(ChunkTree::Greatwood) => trees[1] += 1,
                    None => {}
                }
            }
            trees
        };
        let [silverwoods, greatwoods] = count(false, "forest");
        assert!((850..=1150).contains(&silverwoods), "{silverwoods}");
        // 1 in 20 of the 99 in 100 that are left.
        assert!((4650..=5250).contains(&greatwoods), "{greatwoods}");
        assert_eq!(count(true, "forest"), [0, 0]);
        // The taiga has the greatwood flag only, which nothing asks for.
        assert_eq!(count(false, "taiga"), [0, 0]);
    }
}
