//! Aura node placement (`ThaumcraftWorldGenerator#generateAura`): where a new chunk's node
//! hangs, its level and type, and the totem under it.
//!
//! Pure: the caller answers what is in the world as a [`Site`], registers the node and
//! places the [`Totem`]. Positions are `[x, y, z]`.

use crate::aura::node::NodeType;
use rekkit_core::util::XorShift64;

/// No node is generated with another this near.
pub const SPACING: i32 = 64;
/// The most totems on one tile.
pub const MAX_TOTEMS: u8 = 4;
/// A structure node's height over the surface.
pub const STRUCTURE_NODE_HEIGHT: i32 = 3;

/// The lowest y a column's search for air starts from.
const SEARCH_FROM: i32 = 5;
/// Where that search gives up: over any world's top. The original has no end.
const SEARCH_TO: i32 = 4096;
/// The most a node rises at a time.
const MAX_RISE: i32 = 5;
/// The search for grass under leaves goes no lower.
const LEAVES_STOP_Y: i32 = 40;

/// What the original tells apart in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Here {
    Air,
    Leaves,
    Grass,
    /// Sand, dirt, stone or netherrack.
    Ground,
    /// A snow layer, not the full block.
    Snow,
    TallGrass,
    Other,
}

/// The two options (`config.rs`). At 0 or less the original crashes; here the roll always
/// succeeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rarity {
    /// One chunk in this many has a node.
    pub node: i32,
    /// One node in this many is pure, dark or unstable.
    pub special: i32,
}

/// The world as the placement asks for it.
pub trait Site {
    /// Air above the world's top.
    fn here(&self, pos: [i32; 3]) -> Here;
    /// The y over the column's highest block that dims light (`World#getHeightValue`).
    fn surface(&self, x: i32, z: i32) -> i32;
    /// The aura of the column's biome (`biomes::biome_info`).
    fn aura(&self, x: i32, z: i32) -> u16;
    /// Whether any node of this dimension is within `range` (`AuraNodes::is_nearby`).
    fn node_nearby(&self, pos: [i32; 3], range: i32) -> bool;
    fn is_nether(&self) -> bool;
}

/// An obsidian tile in place of the ground, and the obsidian totems standing on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totem {
    pub tile: [i32; 3],
    /// 1 to [`MAX_TOTEMS`].
    pub height: u8,
}

/// A node to register; its level is its base too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewNode {
    pub pos: [i32; 3],
    pub level: u16,
    pub kind: NodeType,
    pub totem: Option<Totem>,
}

fn one_in(rng: &mut XorShift64, n: i32) -> bool {
    rng.below(u64::try_from(n).unwrap_or(0)) == 0
}

/// 0 to `n - 1`.
fn below(rng: &mut XorShift64, n: i32) -> i32 {
    rng.below(n.unsigned_abs().into()) as i32
}

/// The first y from 5 up with air over it: the floor of the lowest open space, which may
/// be a cave.
fn first_uncovered_y(site: &impl Site, x: i32, z: i32) -> i32 {
    (SEARCH_FROM..SEARCH_TO)
        .find(|y| site.here([x, y + 1, z]) == Here::Air)
        .unwrap_or(SEARCH_TO)
}

fn node_y(rng: &mut XorShift64, site: &impl Site, x: i32, z: i32) -> i32 {
    let is_air = |y| site.here([x, y, z]) == Here::Air;
    let mut y = first_uncovered_y(site, x, z);
    if is_air(y + 1) {
        y += 1;
    }
    let mut rise = below(rng, MAX_RISE + 1);
    if is_air(y + rise) {
        y += rise;
        if rise == MAX_RISE {
            rise = below(rng, MAX_RISE);
        }
        if is_air(y + rise) {
            y += rise;
        }
    }
    y
}

fn roll_type(rng: &mut XorShift64, special: i32) -> NodeType {
    if !one_in(rng, special) {
        return NodeType::Normal;
    }
    match rng.below(3) {
        0 => NodeType::Pure,
        1 => NodeType::Dark,
        _ => NodeType::Unstable,
    }
}

/// The y of the block a totem's tile would replace, if it is ground.
///
/// In the Nether the original looks one block under the floor of the lowest open space, so
/// the floor itself is in the way and no totem stands there, unless that space reaches
/// down to y 5. The port keeps this.
fn totem_ground(site: &impl Site, x: i32, z: i32) -> Option<i32> {
    let here = |y| site.here([x, y, z]);
    let top = if site.is_nether() {
        first_uncovered_y(site, x, z)
    } else {
        site.surface(x, z)
    };
    let mut y = top - 1;
    if here(y) == Here::Leaves {
        loop {
            y -= 1;
            if here(y) == Here::Grass || y <= LEAVES_STOP_Y {
                break;
            }
        }
    }
    if matches!(here(y), Here::Snow | Here::TallGrass) {
        y -= 1;
    }
    matches!(here(y), Here::Grass | Here::Ground).then_some(y)
}

fn totem(rng: &mut XorShift64, site: &impl Site, x: i32, z: i32) -> Option<Totem> {
    let y = totem_ground(site, x, z)?;
    let mut height = 0;
    while height < MAX_TOTEMS && site.here([x, y + i32::from(height) + 1, z]) == Here::Air {
        height += 1;
        if height > 1 && rng.below(4) == 0 {
            break;
        }
    }
    (height > 0).then_some(Totem {
        tile: [x, y, z],
        height,
    })
}

/// The random node of a new chunk, if it gets one. Only for a chunk without a node from a
/// mound, hilltop stones or a structure.
pub fn place(
    rng: &mut XorShift64,
    site: &impl Site,
    [chunk_x, chunk_z]: [i32; 2],
    rarity: Rarity,
) -> Option<NewNode> {
    if !one_in(rng, rarity.node) {
        return None;
    }
    let x = chunk_x * 16 + below(rng, 16);
    let z = chunk_z * 16 + below(rng, 16);
    let pos = [x, node_y(rng, site, x, z), z];
    if site.node_nearby(pos, SPACING) {
        return None;
    }
    let half = site.aura(x, z) / 2;
    let level = half + rng.below(half.into()) as u16;
    let kind = roll_type(rng, rarity.special);
    let totem_odds = if kind != NodeType::Normal || site.is_nether() {
        2
    } else {
        6
    };
    let totem = if one_in(rng, totem_odds) {
        totem(rng, site, x, z)
    } else {
        None
    };
    Some(NewNode {
        pos,
        level,
        kind,
        totem,
    })
}

/// The normal node over a temple or witch hut whose column's surface is at `surface`: its
/// position and level (800 to 999). Nodes nearby do not stop it.
pub fn structure_node(rng: &mut XorShift64, [x, surface, z]: [i32; 3]) -> ([i32; 3], u16) {
    (
        [x, surface + STRUCTURE_NODE_HEIGHT, z],
        800 + rng.below(200) as u16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aura::node::AuraNodes;

    const ALWAYS: Rarity = Rarity {
        node: 1,
        special: 75,
    };
    const RUNS: u64 = 20_000;
    /// The y over the test world's ground.
    const TOP: i32 = 64;

    /// The same column everywhere, from a function of y.
    struct World<F> {
        column: F,
        surface: i32,
        aura: u16,
        nether: bool,
        nodes: AuraNodes,
    }

    impl<F: Fn(i32) -> Here> Site for World<F> {
        fn here(&self, [_, y, _]: [i32; 3]) -> Here {
            (self.column)(y)
        }
        fn surface(&self, _: i32, _: i32) -> i32 {
            self.surface
        }
        fn aura(&self, _: i32, _: i32) -> u16 {
            self.aura
        }
        fn node_nearby(&self, pos: [i32; 3], range: i32) -> bool {
            self.nodes.is_nearby(pos, range, None)
        }
        fn is_nether(&self) -> bool {
            self.nether
        }
    }

    fn world<F: Fn(i32) -> Here>(column: F) -> World<F> {
        World {
            column,
            surface: TOP,
            aura: 600,
            nether: false,
            nodes: AuraNodes::default(),
        }
    }

    fn flat(y: i32) -> Here {
        match y {
            TOP.. => Here::Air,
            63 => Here::Grass,
            _ => Here::Ground,
        }
    }

    fn rng(run: u64) -> XorShift64 {
        XorShift64::new((run + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn runs(site: &impl Site, rarity: Rarity) -> Vec<NewNode> {
        (0..RUNS)
            .filter_map(|run| place(&mut rng(run), site, [0, 0], rarity))
            .collect()
    }

    fn totems(site: &impl Site) -> Vec<Totem> {
        (0..RUNS)
            .filter_map(|run| totem(&mut rng(run), site, 0, 0))
            .collect()
    }

    /// `count` of `total` is `odds`, to five standard deviations.
    fn assert_odds(count: usize, total: usize, odds: f64) {
        let total = total as f64;
        let off = (count as f64 - total * odds).abs();
        let allowed = 5.0 * (total * odds * (1.0 - odds)).sqrt();
        assert!(off <= allowed, "{count} of {total}, expected {odds}");
    }

    #[test]
    fn the_same_seed_places_the_same_node() {
        let site = world(flat);
        for run in 0..100 {
            let first = place(&mut rng(run), &site, [3, -7], ALWAYS);
            assert!(first.is_some());
            assert_eq!(first, place(&mut rng(run), &site, [3, -7], ALWAYS));
        }
    }

    #[test]
    fn one_chunk_in_node_rarity_has_a_node() {
        let site = world(flat);
        for node in [23, 4] {
            let nodes = runs(&site, Rarity { node, special: 75 });
            assert_odds(nodes.len(), RUNS as usize, 1.0 / f64::from(node));
        }
        for node in [1, 0, -3] {
            let nodes = runs(&site, Rarity { node, special: 75 });
            assert_eq!(nodes.len(), RUNS as usize);
        }
    }

    #[test]
    fn a_node_hangs_in_its_chunk_on_any_column() {
        let site = world(flat);
        let mut seen = [[false; 16]; 2];
        for run in 0..RUNS {
            let [x, _, z] = place(&mut rng(run), &site, [2, -3], ALWAYS).unwrap().pos;
            seen[0][usize::try_from(x - 32).unwrap()] = true;
            seen[1][usize::try_from(z + 48).unwrap()] = true;
        }
        assert_eq!(seen, [[true; 16]; 2]);
    }

    #[test]
    fn in_the_open_a_node_rises_twice_from_the_first_air() {
        let mut counts = [0; 10];
        for node in runs(&world(flat), ALWAYS) {
            counts[usize::try_from(node.pos[1] - TOP).unwrap()] += 1;
        }
        // Twice 0 to 4, or 5 and then 0 to 4 more.
        let of_30 = [5, 0, 5, 0, 5, 1, 6, 1, 6, 1];
        for (count, share) in counts.into_iter().zip(of_30) {
            assert_odds(count, RUNS as usize, f64::from(share) / 30.0);
        }
    }

    #[test]
    fn a_node_stays_in_the_air_it_found() {
        // A cave two blocks high under the surface: a rise into its roof is not made.
        let cave = world(|y| match y {
            20..=21 => Here::Air,
            _ => flat(y),
        });
        let mut seen = [0; 2];
        for node in runs(&cave, ALWAYS) {
            seen[usize::try_from(node.pos[1] - 20).unwrap()] += 1;
        }
        // Only a rise of 1 fits, and only once.
        assert_odds(seen[1], RUNS as usize, 1.0 / 6.0);

        // A column without air still ends.
        let solid = world(|_| Here::Other);
        assert!(place(&mut rng(0), &solid, [0, 0], ALWAYS).is_some());
    }

    #[test]
    fn no_node_within_64_blocks_of_another() {
        let mut site = world(flat);
        site.nodes.register_at_block(1, NodeType::Dark, [8, 66, 8]);
        assert_eq!(runs(&site, ALWAYS), []);
        assert!(place(&mut rng(0), &site, [6, 0], ALWAYS).is_some());
    }

    #[test]
    fn the_level_is_half_the_aura_and_up_to_the_other_half() {
        for (aura, low, high) in [(600, 300, 599), (300, 150, 299), (200, 100, 199)] {
            let site = World {
                aura,
                ..world(flat)
            };
            let levels: Vec<u16> = runs(&site, ALWAYS).iter().map(|n| n.level).collect();
            assert_eq!(levels.iter().min(), Some(&low));
            assert_eq!(levels.iter().max(), Some(&high));
        }
    }

    #[test]
    fn one_node_in_special_node_rarity_is_special_evenly() {
        let site = world(flat);
        for special in [75, 6] {
            let nodes = runs(&site, Rarity { node: 1, special });
            for kind in [NodeType::Pure, NodeType::Dark, NodeType::Unstable] {
                let count = nodes.iter().filter(|n| n.kind == kind).count();
                assert_odds(count, nodes.len(), 1.0 / f64::from(special * 3));
            }
        }
    }

    #[test]
    fn a_totem_stands_under_one_normal_node_in_six_and_one_special_in_two() {
        let site = world(flat);
        for (special, odds) in [(i32::MAX, 1.0 / 6.0), (1, 0.5)] {
            let nodes = runs(&site, Rarity { node: 1, special });
            let count = nodes.iter().filter(|n| n.totem.is_some()).count();
            assert_odds(count, nodes.len(), odds);
            for node in &nodes {
                if let Some(totem) = node.totem {
                    assert_eq!(totem.tile, [node.pos[0], TOP - 1, node.pos[2]]);
                }
            }
        }
    }

    #[test]
    fn in_the_open_a_totem_is_two_to_four_high() {
        let totems = totems(&world(flat));
        assert_eq!(totems.len(), RUNS as usize);
        for (height, odds) in [(1, 0.0), (2, 0.25), (3, 3.0 / 16.0), (4, 9.0 / 16.0)] {
            let count = totems.iter().filter(|t| t.height == height).count();
            assert_odds(count, totems.len(), odds);
        }
    }

    #[test]
    fn a_totem_stops_under_a_roof() {
        let roofed = |air: i32| world(move |y| if y >= TOP + air { Here::Other } else { flat(y) });
        assert_eq!(totems(&roofed(0)), []);
        for height in [1, 2] {
            let totems = totems(&roofed(height.into()));
            assert_eq!(totems.len(), RUNS as usize);
            assert!(totems.iter().all(|t| t.height == height));
        }
    }

    #[test]
    fn a_totem_needs_natural_ground() {
        let on = |top: Here| world(move |y| if y == TOP - 1 { top } else { flat(y) });
        assert_eq!(totems(&on(Here::Ground)).len(), RUNS as usize);
        assert_eq!(totems(&on(Here::Other)), []);
        // The plant or snow over the ground takes the air a totem needs.
        for cover in [Here::Snow, Here::TallGrass] {
            assert_eq!(totem_ground(&on(cover), 0, 0), Some(TOP - 2));
            assert_eq!(totems(&on(cover)), []);
        }
    }

    #[test]
    fn under_a_tree_the_totem_stands_on_the_grass() {
        let tree = World {
            surface: TOP + 6,
            ..world(|y| match y {
                68..=69 => Here::Leaves,
                _ => flat(y),
            })
        };
        let under_tree = totems(&tree);
        assert_eq!(under_tree.len(), RUNS as usize);
        assert!(under_tree.iter().all(|t| t.tile == [0, TOP - 1, 0]));

        // Without grass the search ends at y 40, inside the ground.
        let no_grass = World {
            surface: TOP + 6,
            ..world(|y| match y {
                68..=69 => Here::Leaves,
                TOP.. => Here::Air,
                _ => Here::Ground,
            })
        };
        assert_eq!(totem_ground(&no_grass, 0, 0), Some(LEAVES_STOP_Y));
        assert_eq!(totems(&no_grass), []);
    }

    #[test]
    fn the_nether_looks_a_block_too_low_for_totems() {
        let nether = |floor: i32| World {
            surface: 128,
            aura: 300,
            nether: true,
            ..world(move |y| {
                if (floor + 1..100).contains(&y) {
                    Here::Air
                } else {
                    Here::Ground
                }
            })
        };
        let nodes = runs(&nether(40), ALWAYS);
        assert_eq!(nodes.len(), RUNS as usize);
        assert!(nodes.iter().all(|n| n.totem.is_none() && n.pos[1] > 40));

        // Only where the open space reaches down to y 5 is the right block found.
        let deep = runs(&nether(4), ALWAYS);
        let count = deep.iter().filter(|n| n.totem.is_some()).count();
        assert_odds(count, deep.len(), 0.5);
    }

    #[test]
    fn a_structure_node_is_strong_and_three_over_the_surface() {
        let levels: Vec<u16> = (0..RUNS)
            .map(|run| {
                let (pos, level) = structure_node(&mut rng(run), [5, 70, -9]);
                assert_eq!(pos, [5, 73, -9]);
                level
            })
            .collect();
        assert_eq!(levels.iter().min(), Some(&800));
        assert_eq!(levels.iter().max(), Some(&999));
    }
}
