use std::collections::HashMap;

pub mod acacia;
pub mod autumn;
pub mod fir;
pub mod legend_oak;
pub mod redwood;
pub mod swamp;

pub type Pos = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Corner {
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    North,
    South,
    West,
    East,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Autumn {
    Brown,
    Orange,
    Purple,
    Yellow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Log(Axis),
    Quarter(Corner, Axis),
    Leaves,
    Vine(Face),
    Soil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    Leaves,
    Plant,
    Soil,
    Log,
    Water,
    Solid,
    Outside,
}

pub trait View {
    fn cell(&self, at: Pos) -> Cell;
}

pub trait Dice {
    fn below(&mut self, bound: u32) -> u32;

    fn unit(&mut self) -> f64 {
        f64::from(self.below(1 << 24)) / f64::from(1 << 24)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub blocks: Vec<(Pos, Piece)>,
    places: HashMap<Pos, usize>,
}

impl Plan {
    pub fn put(&mut self, at: Pos, piece: Piece) {
        if let Some(&index) = self.places.get(&at) {
            self.blocks[index].1 = piece;
        } else {
            self.places.insert(at, self.blocks.len());
            self.blocks.push((at, piece));
        }
    }

    pub fn holds(&self, at: Pos) -> bool {
        self.places.contains_key(&at)
    }
}
