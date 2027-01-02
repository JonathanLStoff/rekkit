use crate::maze::{
    Rng, BOSS_FIRST, BOSS_LAST, EAST, ENTRANCE, KEY_ROOM, LIBRARY, NEST, NORTH, SOUTH, WEST,
};

pub const SIZE: i32 = 16;
const TOP: i32 = 10;
const WALL: i32 = 2;
const GAP: (i32, i32) = (6, 9);
const DOOR: (i32, i32) = (5, 10);
const DOOR_TOP: i32 = 5;
const GAP_TOP: i32 = 8;
const CENTRE: i32 = 8;
const LOOT_PERCENT: usize = 15;
const CRATE_PERCENT: usize = 20;
const LAYERS: i32 = TOP + 2;

const AIR: &str = "minecraft:air";
const BEDROCK: &str = "thaumrust_4:impassable";
const STONE: &str = "thaumrust_4:ancient_stone";
const TRIM: &str = "thaumrust_4:obsidian_tile";
const CRUST: &str = "thaumrust_4:crusted_stone";
const DOOR_BLOCK: &str = "thaumrust_4:crusted_opening";
const LOCK: &str = "thaumrust_4:ancient_locking_mechanism";
const PORTAL: &str = "thaumrust_4:eldritch_portal";
const URN: &str = "thaumrust_4:old_urn";
const CRATE: &str = "thaumrust_4:abandoned_crate";

pub type Block = ([i32; 3], &'static str);

struct Grid {
    cells: Vec<Option<&'static str>>,
}

impl Grid {
    fn new() -> Self {
        Self {
            cells: vec![None; (SIZE * LAYERS * SIZE) as usize],
        }
    }

    fn index(x: i32, y: i32, z: i32) -> usize {
        ((x * LAYERS + (y + 1)) * SIZE + z) as usize
    }

    fn fill(&mut self, lo: [i32; 3], hi: [i32; 3], id: &'static str) {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    self.cells[Self::index(x, y, z)] = Some(id);
                }
            }
        }
    }

    fn set(&mut self, at: [i32; 3], id: &'static str) {
        self.fill(at, at, id);
    }

    fn finish(self, origin: [i32; 3]) -> Vec<Block> {
        let mut out = Vec::new();
        for x in 0..SIZE {
            for y in -1..=TOP {
                for z in 0..SIZE {
                    if let Some(id) = self.cells[Self::index(x, y, z)] {
                        out.push(([origin[0] + x, origin[1] + y, origin[2] + z], id));
                    }
                }
            }
        }
        out
    }
}

pub fn cell_blocks(origin: [i32; 3], kind: u8, open: u8, seed: u64) -> Vec<Block> {
    let mut rng = Rng::new(seed);
    let mut g = Grid::new();
    let top = SIZE - 1;
    let edge = top - WALL + 1;
    g.fill([0, -1, 0], [top, -1, top], BEDROCK);
    g.fill([0, 0, 0], [top, 0, top], STONE);
    g.fill([0, TOP, 0], [top, TOP, top], STONE);
    g.fill([0, 1, 0], [top, TOP - 1, top], STONE);
    g.fill([WALL, 1, WALL], [top - WALL, TOP - 1, top - WALL], AIR);
    let (a, b) = GAP;
    if open & NORTH != 0 {
        g.fill([a, 1, 0], [b, GAP_TOP, WALL - 1], AIR);
    }
    if open & SOUTH != 0 {
        g.fill([a, 1, edge], [b, GAP_TOP, top], AIR);
    }
    if open & WEST != 0 {
        g.fill([0, 1, a], [WALL - 1, GAP_TOP, b], AIR);
    }
    if open & EAST != 0 {
        g.fill([edge, 1, a], [top, GAP_TOP, b], AIR);
    }
    match kind {
        ENTRANCE => g.set([CENTRE, 1, CENTRE], PORTAL),
        KEY_ROOM => {
            for (x, z) in [(4, 4), (4, 11), (11, 4), (11, 11)] {
                g.fill([x, 1, z], [x, 7, z], STONE);
            }
            g.set([CENTRE, 1, CENTRE], TRIM);
        }
        NEST => {
            for x in 3..=12 {
                for z in 3..=12 {
                    if rng.below(100) < LOOT_PERCENT {
                        let id = if rng.below(100) < CRATE_PERCENT {
                            CRATE
                        } else {
                            URN
                        };
                        g.set([x, 1, z], id);
                    }
                }
            }
            g.fill([CENTRE, 2, CENTRE], [CENTRE, 4, CENTRE], CRUST);
        }
        LIBRARY => {
            for (x, z) in [(5, 5), (5, 10), (10, 5), (10, 10)] {
                g.fill([x, 1, z], [x, 8, z], TRIM);
            }
            g.set([CENTRE, 1, CENTRE], STONE);
            g.set([CENTRE, 2, CENTRE], TRIM);
        }
        BOSS_FIRST..=BOSS_LAST => {
            let door = if open & NORTH != 0 {
                Some(([DOOR.0, 1, 0], [DOOR.1, DOOR_TOP, WALL - 1], [CENTRE, 3, 0]))
            } else if open & SOUTH != 0 {
                Some(([DOOR.0, 1, edge], [DOOR.1, DOOR_TOP, top], [CENTRE, 3, top]))
            } else if open & WEST != 0 {
                Some(([0, 1, DOOR.0], [WALL - 1, DOOR_TOP, DOOR.1], [0, 3, CENTRE]))
            } else if open & EAST != 0 {
                Some(([edge, 1, DOOR.0], [top, DOOR_TOP, DOOR.1], [top, 3, CENTRE]))
            } else {
                None
            };
            if let Some((lo, hi, lock)) = door {
                g.fill(lo, hi, DOOR_BLOCK);
                g.set(lock, LOCK);
            }
        }
        _ => {}
    }
    g.finish(origin)
}
