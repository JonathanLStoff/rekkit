//! RustyRails's multiblock shapes: which blocks make a machine, and which one is its master.
//!
//! A pattern is layers of rows of markers, indexed `[y][x][z]` as in the game. Any cell outside a pattern
//! is `O`. `block_at` gives block ids without their namespace, and each marker says what may stand there.

use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    CokeOven,
    BlastFurnace,
    SteamOven,
    RockCrusher,
    WaterTank,
    Turbine,
    IronTank,
    Boiler,
}

/// What the sprite of a block in a structure follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Frame,
    /// A wall whose sprite changes with the machine's state (`W`).
    Window,
    /// The centre of a tank's bottom or top (`M`, `T`).
    Center,
    Firebox,
    Tank {
        high: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub kind: Kind,
    /// The lowest corner.
    pub origin: [i32; 3],
    pub size: [i32; 3],
    pub master: [i32; 3],
    /// Offset from `origin` and marker of every block of the structure.
    cells: Vec<([i32; 3], char)>,
}

impl Structure {
    pub fn blocks(&self) -> Vec<[i32; 3]> {
        self.cells
            .iter()
            .map(|(off, _)| add(self.origin, *off))
            .collect()
    }

    pub fn part(&self, pos: [i32; 3]) -> Part {
        let off = sub(pos, self.origin);
        match self.cells.iter().find(|(o, _)| *o == off) {
            Some((_, 'W')) => Part::Window,
            Some((_, 'M' | 'T')) => Part::Center,
            Some((_, 'F')) => Part::Firebox,
            Some((_, 'H')) => Part::Tank { high: true },
            Some((_, 'L')) => Part::Tank { high: false },
            _ => Part::Frame,
        }
    }
}

/// The complete structures of `kind` that contain `pos`, or None.
/// `block_at` gives a block id, or None for anything that is not one of ours.
pub fn find(
    kind: Kind,
    block_at: &impl Fn([i32; 3]) -> Option<&'static str>,
    pos: [i32; 3],
) -> Option<Structure> {
    patterns(kind).iter().find_map(|pat| {
        pat.parts().find_map(|(off, _)| {
            let origin = sub(pos, off);
            let cells = pat.check(kind, origin, block_at)?;
            Some(Structure {
                kind,
                origin,
                size: pat.size(),
                master: add(origin, pat.master),
                cells,
            })
        })
    })
}

const IRON_WALL: &str = "tank_iron_wall";
const IRON_TANK: [&str; 3] = [IRON_WALL, "tank_iron_gauge", "tank_iron_valve"];
const FIREBOX: [&str; 2] = ["boiler_firebox_solid", "boiler_firebox_liquid"];
const BOILER_LOW: &str = "boiler_tank_pressure_low";
const BOILER_HIGH: &str = "boiler_tank_pressure_high";
const BOILER_SIZES: [(usize, usize); 6] = [(3, 4), (3, 3), (3, 2), (2, 3), (2, 2), (1, 1)];

const COKE_OVEN: &[&[&str]] = &[
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
    &["OOOOO", "OBWBO", "OWAWO", "OBWBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
];

const BLAST_FURNACE: &[&[&str]] = &[
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
    &["OOOOO", "OBWBO", "OWBWO", "OBWBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
];

const STEAM_OVEN: &[&[&str]] = &[
    &["OOO", "OOO", "OOO"],
    &["OOO", "OBB", "OBB"],
    &["OOO", "OBB", "OBB"],
];

const WATER_TANK: &[&[&str]] = &[
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"],
    &["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
    &["OOOOO", "OOOOO", "OOOOO", "OOOOO", "OOOOO"],
];

const ROCK_CRUSHER_LONG: &[&[&str]] = &[
    &["OOOO", "OOOO", "OOOO"],
    &["OOOO", "OBDB", "OBDB"],
    &["OOOO", "OBBB", "OBBB"],
];

const ROCK_CRUSHER_WIDE: &[&[&str]] = &[
    &["OOO", "OOO", "OOO", "OOO"],
    &["OOO", "OBB", "ODD", "OBB"],
    &["OOO", "OBB", "OBB", "OBB"],
];

const TURBINE_LONG: &[&[&str]] = &[
    &["OOOO", "OOOO", "OOOO"],
    &["OOOO", "OBBB", "OBBB"],
    &["OOOO", "OBWB", "OBWB"],
];

const TURBINE_WIDE: &[&[&str]] = &[
    &["OOO", "OOO", "OOO", "OOO"],
    &["OOO", "OBB", "OBB", "OBB"],
    &["OOO", "OBB", "OWW", "OBB"],
];

/// Markers that are part of the structure, and the anchors a block can be found from.
fn is_part(mark: char) -> bool {
    !matches!(mark, 'A' | 'O' | 'D')
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

/// The machine's own block id, for the single-block machines.
fn own(kind: Kind) -> &'static str {
    match kind {
        Kind::CokeOven => "coke_oven",
        Kind::BlastFurnace => "blast_furnace",
        Kind::SteamOven => "steam_oven",
        Kind::RockCrusher => "rock_crusher",
        Kind::WaterTank => "tank_water",
        Kind::Turbine => "turbine",
        Kind::IronTank | Kind::Boiler => "",
    }
}

/// Whether `id` is a block of this machine (`O` cells must not be one).
fn member(kind: Kind, id: &str) -> bool {
    match kind {
        Kind::IronTank => IRON_TANK.contains(&id),
        Kind::Boiler => FIREBOX.contains(&id) || id == BOILER_LOW || id == BOILER_HIGH,
        _ => id == own(kind),
    }
}

fn allowed(kind: Kind, mark: char, id: &str) -> bool {
    match (kind, mark) {
        (Kind::IronTank, 'B') => id == IRON_WALL,
        (Kind::IronTank, 'W' | 'M' | 'T') => IRON_TANK.contains(&id),
        (Kind::Boiler, 'H') => id == BOILER_HIGH,
        (Kind::Boiler, 'L') => id == BOILER_LOW,
        (_, 'B' | 'W') => id == own(kind),
        _ => false,
    }
}

/// `fire` holds the firebox type of the first `F` cell: every firebox of a boiler is the same kind.
fn accepts(
    kind: Kind,
    mark: char,
    id: Option<&'static str>,
    fire: &mut Option<&'static str>,
) -> bool {
    match mark {
        'D' => true,
        'A' => matches!(id, Some("air" | "lava")),
        'O' => !id.is_some_and(|id| member(kind, id)),
        'F' => match id {
            Some(id) if FIREBOX.contains(&id) => *fire.get_or_insert(id) == id,
            _ => false,
        },
        _ => id.is_some_and(|id| allowed(kind, mark, id)),
    }
}

struct Pattern {
    /// `[y][x][z]`.
    layers: Vec<Vec<Vec<char>>>,
    master: [i32; 3],
}

impl Pattern {
    fn fixed(layers: &[&[&str]]) -> Self {
        Self {
            layers: layers
                .iter()
                .map(|layer| layer.iter().map(|row| row.chars().collect()).collect())
                .collect(),
            master: [1, 1, 1],
        }
    }

    fn at(&self, [x, y, z]: [i32; 3]) -> char {
        let idx = |v: i32| usize::try_from(v).ok();
        idx(y)
            .and_then(|y| self.layers.get(y))
            .and_then(|rows| idx(x).and_then(|x| rows.get(x)))
            .and_then(|cols| idx(z).and_then(|z| cols.get(z)))
            .copied()
            .unwrap_or('O')
    }

    /// `[x, y, z]` extents.
    fn size(&self) -> [i32; 3] {
        [
            self.layers[0].len() as i32,
            self.layers.len() as i32,
            self.layers[0][0].len() as i32,
        ]
    }

    fn offsets(&self) -> impl Iterator<Item = [i32; 3]> {
        let [sx, sy, sz] = self.size();
        (0..sx).flat_map(move |x| (0..sy).flat_map(move |y| (0..sz).map(move |z| [x, y, z])))
    }

    fn parts(&self) -> impl Iterator<Item = ([i32; 3], char)> + '_ {
        self.offsets()
            .map(|off| (off, self.at(off)))
            .filter(|(_, mark)| is_part(*mark))
    }

    fn check(
        &self,
        kind: Kind,
        origin: [i32; 3],
        block_at: &impl Fn([i32; 3]) -> Option<&'static str>,
    ) -> Option<Vec<([i32; 3], char)>> {
        let mut fire = None;
        let mut cells = Vec::new();
        for off in self.offsets() {
            let mark = self.at(off);
            if !accepts(kind, mark, block_at(add(origin, off)), &mut fire) {
                return None;
            }
            if is_part(mark) {
                cells.push((off, mark));
            }
        }
        Some(cells)
    }
}

/// `IronTank`: an `n` by `n` tank, `h` layers high. The bottom and top rings are walls, the sides are
/// windows, and the middle is air inside a shell of walls (stacking allowed).
fn iron_tank(n: usize, h: usize) -> Pattern {
    let c = (n - 1) / 2;
    let last = n - 1;
    let mark = |y: usize, x: usize, z: usize| {
        let ring = x == 0 || x == last || z == 0 || z == last;
        let corner = (x == 0 || x == last) && (z == 0 || z == last);
        let centre = x == c && z == c;
        if y == 0 {
            if ring {
                'B'
            } else if centre {
                'M'
            } else {
                'W'
            }
        } else if y == h - 1 {
            if ring {
                'B'
            } else if centre {
                'T'
            } else {
                'W'
            }
        } else if corner {
            'B'
        } else if ring {
            'W'
        } else {
            'A'
        }
    };
    Pattern {
        layers: (0..h)
            .map(|y| {
                (0..n)
                    .map(|x| (0..n).map(|z| mark(y, x, z)).collect())
                    .collect()
            })
            .collect(),
        master: [c as i32, 0, c as i32],
    }
}

/// `Boiler`: a firebox layer, then `th` tank layers of `H` (high) or `L` (low), all `w` by `w`, inside a ring.
fn boiler(w: usize, th: usize, tank: char) -> Pattern {
    Pattern {
        layers: (0..th + 3)
            .map(|y| {
                (0..w + 2)
                    .map(|x| {
                        (0..w + 2)
                            .map(|z| {
                                let inside = (1..=w).contains(&x) && (1..=w).contains(&z);
                                match y {
                                    1 if inside => 'F',
                                    y if (2..=th + 1).contains(&y) && inside => tank,
                                    _ => 'O',
                                }
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect(),
        master: [1, 1, 1],
    }
}

/// The patterns of `kind`, biggest first.
fn patterns(kind: Kind) -> Vec<Pattern> {
    let mut list = match kind {
        Kind::CokeOven => vec![Pattern::fixed(COKE_OVEN)],
        Kind::BlastFurnace => vec![Pattern::fixed(BLAST_FURNACE)],
        Kind::SteamOven => vec![Pattern::fixed(STEAM_OVEN)],
        Kind::WaterTank => vec![Pattern::fixed(WATER_TANK)],
        Kind::RockCrusher => vec![
            Pattern::fixed(ROCK_CRUSHER_LONG),
            Pattern::fixed(ROCK_CRUSHER_WIDE),
        ],
        Kind::Turbine => vec![Pattern::fixed(TURBINE_LONG), Pattern::fixed(TURBINE_WIDE)],
        Kind::IronTank => (3..=9)
            .step_by(2)
            .flat_map(|n| (4..=8).map(move |h| iron_tank(n, h)))
            .collect(),
        Kind::Boiler => ['H', 'L']
            .iter()
            .flat_map(|&tank| BOILER_SIZES.iter().map(move |&(w, th)| boiler(w, th, tank)))
            .collect(),
    };
    list.sort_by_key(|pat| std::cmp::Reverse(pat.parts().count()));
    list
}
