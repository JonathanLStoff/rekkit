//! Which blocks belong to a network (`GridEnumeration`).

use crate::power;
use std::collections::{HashSet, VecDeque};

pub type Pos = [i32; 3];

/// Down, up, north, south, west, east; the opposite of a side is `side ^ 1`.
pub const SIDES: [Pos; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// The original's colours, in its order.
pub const COLORS: [&str; 7] = ["blue", "black", "white", "brown", "red", "yellow", "green"];

pub fn beside([x, y, z]: Pos, side: usize) -> Pos {
    let [a, b, c] = SIDES[side];
    [x + a, y + b, z + c]
}

/// A block of the mod as its neighbours see it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Node {
    /// Two blocks of different colours do not join.
    pub color: Option<usize>,
    /// The side its tip is on: nothing joins there.
    pub tip: Option<usize>,
    pub cable: bool,
    pub controller: bool,
    /// Units a tick.
    pub drain: f32,
}

/// Whether `a` joins `b`, which is on this side of it.
pub fn joined(a: &Node, b: &Node, side: usize) -> bool {
    let colors = a.color.zip(b.color).is_none_or(|(a, b)| a == b);
    colors && a.tip != Some(side) && b.tip != Some(side ^ 1)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Grid {
    pub blocks: Vec<Pos>,
    pub controllers: usize,
    /// Units a tick.
    pub drain: f32,
}

/// Everything joined to the controller at `start`.
pub fn explore(start: Pos, look: &mut dyn FnMut(Pos) -> Option<Node>) -> Grid {
    let mut grid = Grid::default();
    let Some(first) = look(start) else {
        return grid;
    };
    let mut seen = HashSet::from([start]);
    let mut open = VecDeque::from([(start, first)]);
    let (mut cables, mut machines) = (0, 0.0);
    while let Some((pos, node)) = open.pop_front() {
        grid.blocks.push(pos);
        grid.controllers += usize::from(node.controller);
        cables += usize::from(node.cable);
        machines += node.drain;
        for side in 0..SIDES.len() {
            let at = beside(pos, side);
            if seen.contains(&at) {
                continue;
            }
            if let Some(next) = look(at) {
                if joined(&node, &next, side) {
                    seen.insert(at);
                    open.push_back((at, next));
                }
            }
        }
    }
    grid.drain = power::drain(cables, machines);
    grid
}
