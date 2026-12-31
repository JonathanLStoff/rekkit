use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

pub mod canopy;
pub mod darkwood;
pub mod hollow;
pub mod huge_canopy;
pub mod magic;
pub mod mangrove;
pub mod oak;
pub mod rainbow;

pub type Pos = [i32; 3];

pub type Tree = Vec<(Pos, Piece)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Log(u8),
    Leaves(u8),
    Hedge(u8),
    Root,
    Core(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    Leaves,
    Plant,
    Soil,
    Log,
    Solid,
}

pub trait View {
    fn cell(&self, offset: Pos) -> Cell;
}

pub trait Dice {
    fn below(&mut self, bound: u32) -> u32;

    fn unit(&mut self) -> f64 {
        f64::from(self.below(1 << 24)) / f64::from(1 << 24)
    }
}

pub fn roll(dice: &mut dyn Dice, bound: i32) -> i32 {
    if bound <= 0 {
        0
    } else {
        dice.below(bound as u32) as i32
    }
}

pub fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn offset(distance: f64, angle: f64, tilt: f64) -> Pos {
    let a = angle * TAU;
    let t = tilt * PI;
    [
        (a.sin() * t.sin() * distance).round() as i32,
        (t.cos() * distance).round() as i32,
        (a.cos() * t.sin() * distance).round() as i32,
    ]
}

pub fn line(a: Pos, b: Pos) -> Vec<Pos> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = d.iter().map(|v| v.abs()).max().unwrap_or(0);
    if n == 0 {
        return vec![a];
    }
    (0..=n)
        .map(|i| {
            let t = f64::from(i) / f64::from(n);
            [0, 1, 2].map(|k| a[k] + (f64::from(d[k]) * t).round() as i32)
        })
        .collect()
}

pub fn lerp(a: Pos, b: Pos, f: f64) -> Pos {
    [0, 1, 2].map(|k| a[k] + (f64::from(b[k] - a[k]) * f).round() as i32)
}

const SIDES: [Pos; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

pub struct Plan<'a> {
    view: &'a dyn View,
    cells: BTreeMap<Pos, Piece>,
}

impl<'a> Plan<'a> {
    pub fn new(view: &'a dyn View) -> Self {
        Self {
            view,
            cells: BTreeMap::new(),
        }
    }

    pub fn finish(self) -> Tree {
        self.cells.into_iter().collect()
    }

    pub fn cell(&self, p: Pos) -> Cell {
        self.view.cell(p)
    }

    pub fn set(&mut self, p: Pos, piece: Piece) {
        self.cells.insert(p, piece);
    }

    pub fn leaf(&mut self, p: Pos, piece: Piece) {
        let free = matches!(self.view.cell(p), Cell::Air | Cell::Leaves | Cell::Plant);
        let wood = matches!(
            self.cells.get(&p),
            Some(Piece::Log(_) | Piece::Core(_) | Piece::Root)
        );
        if free && !wood {
            self.cells.insert(p, piece);
        }
    }

    pub fn draw(&mut self, a: Pos, b: Pos, piece: Piece) {
        for p in line(a, b) {
            self.cells.insert(p, piece);
        }
    }

    pub fn branch(&mut self, start: Pos, len: f64, angle: f64, tilt: f64, piece: Piece) -> Pos {
        let end = add(start, offset(len, angle, tilt));
        self.draw(start, end, piece);
        end
    }

    pub fn disc(&mut self, c: Pos, rad: i32, piece: Piece) {
        for dx in 0..=rad {
            for dz in 0..=rad {
                let (lo, hi) = (dx.min(dz), dx.max(dz));
                let dist = if (dx, dz) == (3, 3) {
                    6
                } else {
                    (f64::from(hi) + f64::from(lo) * 0.5) as i32
                };
                if dist <= rad {
                    for sx in [-1, 1] {
                        for sz in [-1, 1] {
                            self.leaf(add(c, [sx * dx, 0, sz * dz]), piece);
                        }
                    }
                }
            }
        }
    }

    pub fn blob(&mut self, c: Pos, rad: i32, piece: Piece) {
        for dx in 0..=rad {
            for dy in 0..=rad {
                for dz in 0..=rad {
                    let mut v = [dx, dy, dz];
                    v.sort_unstable();
                    let dist =
                        (f64::from(v[2]) + f64::from(v[1]) * 0.5 + f64::from(v[0]) * 0.25) as i32;
                    if dist > rad {
                        continue;
                    }
                    for sx in [-1, 1] {
                        for sy in [-1, 1] {
                            for sz in [-1, 1] {
                                self.leaf(add(c, [sx * dx, sy * dy, sz * dz]), piece);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn air_around(&self, p: Pos) -> bool {
        SIDES
            .iter()
            .chain(std::iter::once(&[0, 1, 0]))
            .any(|s| self.cell(add(p, *s)) == Cell::Air)
    }

    pub fn solid(&self, p: Pos) -> bool {
        !matches!(self.cell(p), Cell::Air | Cell::Plant)
    }

    pub fn near_solid(&self, p: Pos) -> bool {
        SIDES.iter().any(|s| self.solid(add(p, *s)))
    }
}

pub fn root_line(plan: &mut Plan<'_>, start: Pos, end: Pos) {
    let solid_end = plan.solid(end);
    for p in line(start, end) {
        if solid_end || plan.cell(p) != Cell::Air || plan.near_solid(p) {
            plan.set(p, Piece::Root);
        }
    }
}

pub fn root_walk(plan: &mut Plan<'_>, start: Pos, end: Pos, branch: u8) {
    let mut rooting = false;
    for p in line(start, end) {
        let below = add(p, [0, -1, 0]);
        if !rooting && plan.cell(below) != Cell::Soil && plan.air_around(p) {
            plan.set(p, Piece::Log(branch));
            plan.set(below, Piece::Log(branch));
        } else {
            rooting = true;
            plan.set(p, Piece::Root);
            plan.set(below, Piece::Root);
        }
    }
}
