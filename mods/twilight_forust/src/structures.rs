use crate::trees::Dice;

pub mod dark_tower;
pub mod dark_tower_rooms;
pub mod grid;
pub mod hedge_maze;
pub mod hollow_hill;
pub mod hollow_tree;
pub mod hydra_lair;
pub mod labyrinth;
pub mod labyrinth_rooms;
pub mod leaf_sphere;
pub mod lich_tower;
pub mod lich_tower_paths;
pub mod lich_tower_roofs;
pub mod lich_tower_rooms;
pub mod maze;
pub mod naga_courtyard;
pub mod quest_grove;

pub type Pos = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Block {
    pub id: &'static str,
    pub props: &'static [(&'static str, &'static str)],
}

pub const fn block(id: &'static str) -> Block {
    Block { id, props: &[] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Set(Block),
    Fill(Block),
    Chest {
        table: &'static str,
        facing: &'static str,
    },
    Container {
        block: Block,
        items: &'static [(u8, &'static str, u8)],
    },
    Spawner {
        mob: &'static str,
    },
    Mob {
        kind: &'static str,
    },
}

pub trait Ground {
    fn height(&self, x: i32, z: i32) -> i32;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub parts: Vec<(Pos, Part)>,
}

impl Plan {
    pub fn set(&mut self, pos: Pos, block: Block) {
        self.parts.push((pos, Part::Set(block)));
    }

    pub fn fill(&mut self, pos: Pos, block: Block) {
        self.parts.push((pos, Part::Fill(block)));
    }

    pub fn cuboid(&mut self, from: Pos, to: Pos, part: Part) {
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    self.parts.push(([x, y, z], part));
                }
            }
        }
    }

    pub fn hollow_cuboid(&mut self, from: Pos, to: Pos, part: Part) {
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    let edge = x == from[0]
                        || x == to[0]
                        || y == from[1]
                        || y == to[1]
                        || z == from[2]
                        || z == to[2];
                    if edge {
                        self.parts.push(([x, y, z], part));
                    }
                }
            }
        }
    }

    pub fn chest(&mut self, pos: Pos, table: &'static str, facing: &'static str) {
        self.parts.push((pos, Part::Chest { table, facing }));
    }

    pub fn spawner(&mut self, pos: Pos, mob: &'static str) {
        self.parts.push((pos, Part::Spawner { mob }));
    }

    pub fn mob(&mut self, pos: Pos, kind: &'static str) {
        self.parts.push((pos, Part::Mob { kind }));
    }

    pub fn bounds(&self) -> Option<(Pos, Pos)> {
        let first = self.parts.first()?.0;
        let (min, max) = self.parts.iter().fold((first, first), |(lo, hi), (p, _)| {
            (
                [lo[0].min(p[0]), lo[1].min(p[1]), lo[2].min(p[2])],
                [hi[0].max(p[0]), hi[1].max(p[1]), hi[2].max(p[2])],
            )
        });
        Some((min, max))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    HollowHill1,
    HollowHill2,
    HollowHill3,
    HedgeMaze,
    NagaCourtyard,
    QuestGrove,
    HydraLair,
    LichTower,
    Labyrinth,
    DarkTower,
    HollowTree,
    LeafSphere,
}

pub struct SeedDice(u64);

impl SeedDice {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
}

impl Dice for SeedDice {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut h = self.0;
        h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
        ((h >> 32) as u32) % bound.max(1)
    }
}

pub fn plan(kind: Kind, seed: u64, _origin: Pos) -> Plan {
    let mut dice = SeedDice::new(seed);
    let mut out = Plan::default();
    match kind {
        Kind::HollowHill1 => hollow_hill::plan(&mut dice, &mut out, 1),
        Kind::HollowHill2 => hollow_hill::plan(&mut dice, &mut out, 2),
        Kind::HollowHill3 => hollow_hill::plan(&mut dice, &mut out, 3),
        Kind::HedgeMaze => hedge_maze::plan(&mut dice, &mut out),
        Kind::NagaCourtyard => naga_courtyard::plan(&mut dice, &mut out),
        Kind::QuestGrove => quest_grove::plan(&mut dice, &mut out),
        Kind::HydraLair => hydra_lair::plan(&mut dice, &mut out),
        Kind::Labyrinth => labyrinth::plan(&mut dice, &mut out),
        Kind::LichTower => lich_tower::plan(&mut dice, &mut out),
        Kind::DarkTower => dark_tower::plan(&mut dice, &mut out),
        Kind::HollowTree => hollow_tree::plan(&mut dice, &mut out),
        Kind::LeafSphere => leaf_sphere::plan(&mut dice, &mut out),
    }
    out
}
