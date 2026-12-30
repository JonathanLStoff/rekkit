//! Hilltop stones (`WorldGenHilltopStones`): the site check and the blocks to place.
//!
//! Pure: the caller answers "what is here" as a [`Here`] and places what [`layout`] lists.
//! Positions are `[x, y, z]`; the centre is the middle of the platform.

use rekkit_core::util::XorShift64;
use std::collections::BTreeMap;

/// No stones below this height.
pub const MIN_Y: i32 = 85;
/// Slots of the chest a tool can land in.
pub const CHEST_SLOTS: u8 = 27;
/// The unstable node's height over the platform.
pub const NODE_HEIGHT: i32 = 5;

/// The points of ground checked, as (x, z) from the centre.
const SITE_POINTS: [(i32, i32); 5] = [(-2, -2), (0, 0), (2, 0), (2, 2), (0, 2)];
/// Half the platform's side.
const REACH: i32 = 3;
/// How far below the platform gaps are filled, and the tallest pillar.
const DEPTH: i32 = 4;
/// Vines below the first of a strand.
const VINE_DROP: i32 = 4;

/// What the original tells apart in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Here {
    Air,
    /// Stone, grass or dirt.
    Ground,
    /// A snow layer, not the full block.
    Snow,
    TallGrass,
    /// Dandelion or poppy.
    Flower,
    Other,
}

/// The side of a vine that clings to its pillar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cling {
    South,
    West,
    North,
    East,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementalTool {
    Axe,
    Sword,
    Shovel,
    Pickaxe,
    Hoe,
}

/// The chest's contents: dungeon loot rolled once per seed, then the tool, which replaces
/// whatever is in its slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChestLoot {
    pub loot_seeds: [u64; 2],
    pub tool: Option<(u8, ElementalTool)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    ObsidianTile,
    MossyCobblestone,
    /// The biome's top block.
    TopBlock,
    ObsidianTotem,
    Vine(Cling),
    WispSpawner,
    Chest(ChestLoot),
}

/// One block to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub pos: [i32; 3],
    pub piece: Piece,
}

fn point_is_valid(here: &impl Fn([i32; 3]) -> Here, [x, y, z]: [i32; 3]) -> bool {
    if y < MIN_Y {
        return false;
    }
    let Some(air) = (0..=2).find(|up| here([x, y + up, z]) == Here::Air) else {
        return false;
    };
    let top = y + air - 1;
    match here([x, top, z]) {
        Here::Ground => true,
        Here::Snow | Here::TallGrass => here([x, top - 1, z]) == Here::Ground,
        Here::Air | Here::Flower | Here::Other => false,
    }
}

/// Whether the stones may stand with their platform's middle at `centre`.
pub fn site_is_valid(here: impl Fn([i32; 3]) -> Here, [x, y, z]: [i32; 3]) -> bool {
    SITE_POINTS
        .iter()
        .all(|(dx, dz)| point_is_valid(&here, [x + dx, y, z + dz]))
}

/// The world with the pieces placed so far over it: later steps see earlier ones.
struct Build<F> {
    here: F,
    /// Keyed by (y, x, z), so the list comes out bottom up.
    placed: BTreeMap<(i32, i32, i32), Piece>,
}

impl<F: Fn([i32; 3]) -> Here> Build<F> {
    fn at(&self, [x, y, z]: [i32; 3]) -> Here {
        if self.placed.contains_key(&(y, x, z)) {
            // Nothing placed is ever air, snow or a plant; no caller needs more.
            Here::Other
        } else {
            (self.here)([x, y, z])
        }
    }

    fn put(&mut self, [x, y, z]: [i32; 3], piece: Piece) {
        self.placed.insert((y, x, z), piece);
    }

    /// A strand from `pos` down, up to [`VINE_DROP`] more while there is air.
    fn grow_vines(&mut self, [x, y, z]: [i32; 3], cling: Cling) {
        self.put([x, y, z], Piece::Vine(cling));
        for drop in 1..=VINE_DROP {
            let pos = [x, y - drop, z];
            if self.at(pos) != Here::Air {
                break;
            }
            self.put(pos, Piece::Vine(cling));
        }
    }

    /// Each side of a pillar's top: 1 in 3, where there is air.
    fn hang_vines(&mut self, rng: &mut XorShift64, [x, y, z]: [i32; 3]) {
        for (pos, cling) in [
            ([x - 1, y, z], Cling::East),
            ([x + 1, y, z], Cling::West),
            ([x, y, z - 1], Cling::South),
            ([x, y, z + 1], Cling::North),
        ] {
            if rng.below(3) == 0 && self.at(pos) == Here::Air {
                self.grow_vines(pos, cling);
            }
        }
    }
}

fn roll_chest(rng: &mut XorShift64) -> ChestLoot {
    let loot_seeds = [rng.next_u64(), rng.next_u64()];
    let tool = (rng.below(10) == 7).then(|| {
        let tool = match rng.below(5) {
            0 => ElementalTool::Axe,
            1 => ElementalTool::Sword,
            2 => ElementalTool::Shovel,
            3 => ElementalTool::Pickaxe,
            _ => ElementalTool::Hoe,
        };
        (rng.below(u64::from(CHEST_SLOTS)) as u8, tool)
    });
    ChestLoot { loot_seeds, tool }
}

fn is_pillar(dx: i32, dz: i32) -> bool {
    (dx.abs() == REACH && dz.abs() == 1) || (dz.abs() == REACH && dx.abs() == 1)
}

/// Every block of the stones, one per position, from the bottom up; `None` when the site does
/// not fit. `snowy` is the biome at the centre: no vines grow there.
pub fn layout(
    rng: &mut XorShift64,
    here: impl Fn([i32; 3]) -> Here,
    centre: [i32; 3],
    snowy: bool,
) -> Option<Vec<Placement>> {
    if !site_is_valid(&here, centre) {
        return None;
    }
    let [cx, cy, cz] = centre;
    let mut build = Build {
        here,
        placed: BTreeMap::new(),
    };
    for dx in -REACH..=REACH {
        for dz in -REACH..=REACH {
            if dx.abs() == REACH && dz.abs() == REACH {
                continue;
            }
            let (x, z) = (cx + dx, cz + dz);
            let floor = if rng.below(2) == 0 {
                Piece::ObsidianTile
            } else {
                Piece::MossyCobblestone
            };
            build.put([x, cy, z], floor);

            let mut growing = is_pillar(dx, dz);
            for step in 1..=DEPTH {
                let under = [x, cy - step, z];
                // Gaps under solid ground are filled too: the original does not stop at it.
                if matches!(
                    build.at(under),
                    Here::Air | Here::Snow | Here::TallGrass | Here::Flower
                ) {
                    build.put(under, Piece::TopBlock);
                }
                if growing {
                    let top = [x, cy + step, z];
                    build.put(top, Piece::ObsidianTotem);
                    if step >= 2 && rng.below(2) == 0 {
                        growing = false;
                        // A pillar that never stops, always 4 high, gets no vines.
                        if !snowy {
                            build.hang_vines(rng, top);
                        }
                    }
                }
            }

            if (dx, dz) == (0, 0) {
                build.put([x, cy, z], Piece::WispSpawner);
                build.put([x, cy + 1, z], Piece::ObsidianTile);
                build.put([x, cy + 2, z], Piece::Chest(roll_chest(rng)));
            }
        }
    }
    Some(
        build
            .placed
            .into_iter()
            .map(|((y, x, z), piece)| Placement {
                pos: [x, y, z],
                piece,
            })
            .collect(),
    )
}

/// The unstable node over placed stones: its position and level (400 to 599).
pub fn node(rng: &mut XorShift64, [x, y, z]: [i32; 3]) -> ([i32; 3], u16) {
    ([x, y + NODE_HEIGHT, z], 400 + rng.below(200) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    const CENTRE: [i32; 3] = [10, 90, -20];
    const RUNS: u64 = 2000;

    /// Solid ground whose top block is one below the centre.
    fn flat([_, y, _]: [i32; 3]) -> Here {
        if y < CENTRE[1] {
            Here::Ground
        } else {
            Here::Air
        }
    }

    fn rng(run: u64) -> XorShift64 {
        XorShift64::new((run + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    type Blocks = HashMap<[i32; 3], Piece>;

    /// The stones, keyed by the offset from the centre.
    fn build(run: u64, here: impl Fn([i32; 3]) -> Here, snowy: bool) -> Blocks {
        let list = layout(&mut rng(run), here, CENTRE, snowy).expect("the site fits");
        let count = list.len();
        let blocks: Blocks = list
            .into_iter()
            .map(|p| {
                let [x, y, z] = p.pos;
                ([x - CENTRE[0], y - CENTRE[1], z - CENTRE[2]], p.piece)
            })
            .collect();
        assert_eq!(blocks.len(), count, "a position is listed twice");
        blocks
    }

    fn pillars(blocks: &Blocks) -> HashMap<(i32, i32), i32> {
        let mut heights = HashMap::new();
        for ([x, _, z], piece) in blocks {
            if *piece == Piece::ObsidianTotem {
                *heights.entry((*x, *z)).or_insert(0) += 1;
            }
        }
        heights
    }

    fn is_vine(piece: &Piece) -> bool {
        matches!(piece, Piece::Vine(_))
    }

    fn chest(blocks: &Blocks) -> ChestLoot {
        match blocks[&[0, 2, 0]] {
            Piece::Chest(loot) => loot,
            other => panic!("no chest but {other:?}"),
        }
    }

    #[test]
    fn eight_pillars_of_two_to_four() {
        let spots = HashSet::from([
            (-3, -1),
            (-3, 1),
            (3, -1),
            (3, 1),
            (-1, -3),
            (1, -3),
            (-1, 3),
            (1, 3),
        ]);
        let mut by_height = HashMap::new();
        for run in 0..RUNS {
            let blocks = build(run, flat, false);
            let pillars = pillars(&blocks);
            assert_eq!(pillars.keys().copied().collect::<HashSet<_>>(), spots);
            for ((x, z), height) in pillars {
                assert!((2..=4).contains(&height));
                for y in 1..=height {
                    assert_eq!(blocks[&[x, y, z]], Piece::ObsidianTotem);
                }
                *by_height.entry(height).or_insert(0u64) += 1;
            }
        }
        // Even odds to stop at 2, then at 3: a half, a quarter, a quarter.
        let total = RUNS * 8;
        assert!(by_height[&2].abs_diff(total / 2) < total / 20);
        assert!(by_height[&3].abs_diff(total / 4) < total / 20);
        assert!(by_height[&4].abs_diff(total / 4) < total / 20);
    }

    #[test]
    fn the_platform_is_seven_wide_without_corners() {
        let mut tiles = 0;
        for run in 0..RUNS {
            // Snowy: a vine could hang past the edge to the platform's height.
            let blocks = build(run, flat, true);
            let floor: Vec<_> = blocks.iter().filter(|(p, _)| p[1] == 0).collect();
            assert_eq!(floor.len(), 45);
            for ([x, _, z], piece) in floor {
                assert!(x.abs() <= 3 && z.abs() <= 3 && !(x.abs() == 3 && z.abs() == 3));
                match piece {
                    Piece::ObsidianTile => tiles += 1,
                    Piece::MossyCobblestone => {}
                    Piece::WispSpawner => assert_eq!((*x, *z), (0, 0)),
                    other => panic!("{other:?} in the platform"),
                }
            }
        }
        let total = RUNS * 44;
        assert!(u64::abs_diff(tiles, total / 2) < total / 50);
    }

    #[test]
    fn the_middle_is_spawner_tile_and_chest() {
        let blocks = build(1, flat, false);
        assert_eq!(blocks[&[0, 0, 0]], Piece::WispSpawner);
        assert_eq!(blocks[&[0, 1, 0]], Piece::ObsidianTile);
        let loot = chest(&blocks);
        assert_ne!(loot.loot_seeds[0], loot.loot_seeds[1]);
    }

    #[test]
    fn one_chest_in_ten_has_one_of_the_five_tools() {
        let runs = RUNS * 5;
        let mut tools = [0u64; 5];
        for run in 0..runs {
            if let Some((slot, tool)) = chest(&build(run, flat, true)).tool {
                assert!(slot < CHEST_SLOTS);
                tools[tool as usize] += 1;
            }
        }
        let total: u64 = tools.iter().sum();
        assert!(total.abs_diff(runs / 10) < runs / 50, "{total}");
        for count in tools {
            assert!(count.abs_diff(runs / 50) < runs / 100, "{tools:?}");
        }
    }

    #[test]
    fn gaps_and_plants_are_filled_four_deep() {
        // A platform on a peak: ground only under the five points checked, plants at one more.
        let peak = |[x, y, z]: [i32; 3]| {
            let (dx, dy, dz) = (x - CENTRE[0], y - CENTRE[1], z - CENTRE[2]);
            match (dx, dy, dz) {
                (_, 0.., _) => Here::Air,
                _ if SITE_POINTS.contains(&(dx, dz)) => Here::Ground,
                (1, -1, 1) => Here::Snow,
                (1, -2, 1) => Here::TallGrass,
                (1, -3, 1) => Here::Flower,
                (1, -4, 1) => Here::Other,
                _ => Here::Air,
            }
        };
        let blocks = build(3, peak, true);
        for y in -4..=-1 {
            assert_eq!(blocks[&[2, y, 1]], Piece::TopBlock);
            assert!(!blocks.contains_key(&[0, y, 0]));
            assert_eq!(blocks.contains_key(&[1, y, 1]), y != -4);
        }
        assert!(blocks.keys().all(|p| p[1] >= -4));
        assert!(!blocks.contains_key(&[3, -1, 3]));
        // Nothing to fill on flat ground.
        assert!(build(3, flat, true).keys().all(|p| p[1] >= 0));
    }

    #[test]
    fn vines_hang_from_a_stopped_pillars_top() {
        let sides = [
            ([-1, 0], Cling::East),
            ([1, 0], Cling::West),
            ([0, -1], Cling::South),
            ([0, 1], Cling::North),
        ];
        let (mut hung, mut stopped) = (0u64, 0u64);
        for run in 0..RUNS {
            let blocks = build(run, flat, false);
            let pillars = pillars(&blocks);
            for (&[x, y, z], piece) in blocks.iter().filter(|(_, p)| is_vine(p)) {
                let Piece::Vine(cling) = *piece else {
                    unreachable!()
                };
                let ([dx, dz], _) = sides.into_iter().find(|(_, c)| *c == cling).unwrap();
                let height = pillars[&(x - dx, z - dz)];
                assert!((0..=height).contains(&y));
                // The strand is whole up to the pillar's top.
                for up in y..=height {
                    assert!(is_vine(&blocks[&[x, up, z]]));
                }
            }
            // Height 2 and 3 always mean the pillar stopped; each side then has 1 in 3.
            for ((x, z), height) in pillars {
                if height < 4 {
                    stopped += 4;
                    hung += sides
                        .iter()
                        .filter(|([dx, dz], cling)| {
                            blocks.get(&[x + dx, height, z + dz]) == Some(&Piece::Vine(*cling))
                        })
                        .count() as u64;
                }
            }
        }
        assert!(hung.abs_diff(stopped / 3) < stopped / 50);
    }

    #[test]
    fn a_strand_is_at_most_five_long() {
        // Bare air outside the platform: only the length limit ends an outer strand.
        let cliff = |[x, y, z]: [i32; 3]| {
            let inside = (x - CENTRE[0]).abs() <= 3 && (z - CENTRE[2]).abs() <= 3;
            if inside && y < CENTRE[1] {
                Here::Ground
            } else {
                Here::Air
            }
        };
        let mut longest = 0;
        for run in 0..RUNS {
            let blocks = build(run, cliff, false);
            for x in [-4, 4] {
                for z in [-1, 1] {
                    let length = (-10..=4)
                        .filter(|y| blocks.get(&[x, *y, z]).is_some_and(is_vine))
                        .count();
                    assert!(length == 0 || length == 5);
                    longest = longest.max(length);
                }
            }
        }
        assert_eq!(longest, 5);
    }

    #[test]
    fn no_vines_in_a_snowy_biome() {
        for run in 0..RUNS {
            assert!(!build(run, flat, true).values().any(is_vine));
        }
    }

    #[test]
    fn refused_below_85() {
        let ground = |top: i32| {
            move |[_, y, _]: [i32; 3]| {
                if y <= top { Here::Ground } else { Here::Air }
            }
        };
        assert!(!site_is_valid(ground(83), [0, 84, 0]));
        assert!(layout(&mut rng(0), ground(83), [0, 84, 0], false).is_none());
        assert!(site_is_valid(ground(84), [0, 85, 0]));
        assert!(layout(&mut rng(0), ground(84), [0, 85, 0], false).is_some());
    }

    /// Flat ground but for one column, given from the centre's y - 2 up; air above it.
    fn with_column(at: (i32, i32), column: &'static [Here]) -> impl Fn([i32; 3]) -> Here {
        move |[x, y, z]| {
            let up = y - (CENTRE[1] - 2);
            if (x - CENTRE[0], z - CENTRE[2]) == at && up >= 0 {
                column.get(up as usize).copied().unwrap_or(Here::Air)
            } else {
                flat([x, y, z])
            }
        }
    }

    #[test]
    fn each_of_the_five_points_needs_valid_ground() {
        use Here::{Air, Flower, Ground, Other, Snow, TallGrass};
        for at in SITE_POINTS {
            let fits = |column| site_is_valid(with_column(at, column), CENTRE);
            assert!(fits(&[Ground, Ground]));
            assert!(fits(&[Ground, Ground, Ground]));
            assert!(fits(&[Ground, Ground, Ground, Ground]));
            assert!(!fits(&[Ground, Ground, Ground, Ground, Ground]));
            assert!(!fits(&[Ground, Air]));
            assert!(!fits(&[Ground, Other]));
            assert!(fits(&[Ground, Snow]));
            assert!(fits(&[Ground, Ground, TallGrass]));
            assert!(!fits(&[Ground, Ground, Flower]));
            assert!(!fits(&[Ground, Other, Snow]));
            assert!(!fits(&[Ground, Snow, TallGrass]));
        }
        // The two corners the original leaves out.
        for at in [(-2, 2), (2, -2)] {
            assert!(site_is_valid(with_column(at, &[Ground, Other]), CENTRE));
        }
    }

    #[test]
    fn the_node_floats_five_above_with_400_to_599() {
        let mut levels = HashSet::new();
        let mut rng = rng(0);
        for _ in 0..RUNS * 5 {
            let (pos, level) = node(&mut rng, CENTRE);
            assert_eq!(pos, [10, 95, -20]);
            levels.insert(level);
        }
        assert_eq!(levels.iter().min(), Some(&400));
        assert_eq!(levels.iter().max(), Some(&599));
    }

    #[test]
    fn the_same_seed_gives_the_same_stones() {
        let stones = |run| layout(&mut rng(run), flat, CENTRE, false);
        assert_eq!(stones(5), stones(5));
        assert_ne!(stones(5), stones(6));
    }
}
