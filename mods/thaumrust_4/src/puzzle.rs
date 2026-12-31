use crate::aspect::{self, AspectList};
use crate::trees::Dice;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const DIRS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

impl Hex {
    pub const CENTRE: Hex = Hex { q: 0, r: 0 };

    pub fn step(self, dir: usize) -> Hex {
        let (dq, dr) = DIRS[dir % 6];
        Hex {
            q: self.q + dq,
            r: self.r + dr,
        }
    }

    pub fn neighbours(self) -> [Hex; 6] {
        std::array::from_fn(|i| self.step(i))
    }
}

pub fn ring(radius: i32) -> Vec<Hex> {
    let mut at = Hex::CENTRE;
    for _ in 0..radius {
        at = at.step(4);
    }
    let mut out = vec![at];
    for side in 0..6 {
        for _ in 0..radius {
            at = at.step(side);
            out.push(at);
        }
    }
    out.pop();
    out
}

pub fn area(radius: i32) -> Vec<Hex> {
    let mut out = Vec::new();
    for q in -radius..=radius {
        for r in (-radius).max(-q - radius)..=radius.min(-q + radius) {
            out.push(Hex { q, r });
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cell {
    Empty,
    Fixed(String),
    Placed(String),
}

impl Cell {
    fn tag(&self) -> Option<&str> {
        match self {
            Cell::Empty => None,
            Cell::Fixed(t) | Cell::Placed(t) => Some(t),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuzzleError {
    NoHex,
    Fixed,
    Filled,
    Empty,
    NoAspect,
    Finished,
}

pub struct Table<'a> {
    pub pools: &'a mut BTreeMap<String, i32>,
    pub bonus: &'a mut AspectList,
    pub discovered: &'a mut BTreeSet<String>,
    pub researcher1: bool,
    pub researcher2: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub key: String,
    pub copies: i32,
    pub complete: bool,
    pub grid: Vec<(Hex, Cell)>,
}

fn cell_at(grid: &[(Hex, Cell)], at: Hex) -> Option<&Cell> {
    grid.iter().find(|(h, _)| *h == at).map(|(_, c)| c)
}

fn blank_ok(grid: &[(Hex, Cell)], at: Hex) -> bool {
    at.neighbours()
        .into_iter()
        .filter(|n| matches!(cell_at(grid, *n), Some(Cell::Fixed(_))))
        .all(|n| {
            n.neighbours()
                .into_iter()
                .filter(|m| cell_at(grid, *m).is_some())
                .count()
                >= 2
        })
}

pub fn linked(a: &str, b: &str, discovered: &BTreeSet<String>) -> bool {
    if !discovered.contains(a) || !discovered.contains(b) {
        return false;
    }
    let parts = |t: &str| aspect::find(t).and_then(|x| x.parts);
    parts(a).is_some_and(|(p, q)| p == b || q == b)
        || parts(b).is_some_and(|(p, q)| p == a || q == a)
}

fn charge(tag: &str, pools: &mut BTreeMap<String, i32>, bonus: &mut AspectList) -> Option<()> {
    match pools.get_mut(tag) {
        Some(n) if *n > 0 => {
            *n -= 1;
            Some(())
        }
        _ => bonus.remove(tag, 1).then_some(()),
    }
}

fn spend(tag: &str, t: &mut Table, dice: &mut dyn Dice) -> Result<(), PuzzleError> {
    if t.researcher2 && dice.unit() < 0.1 {
        return Ok(());
    }
    charge(tag, t.pools, t.bonus).ok_or(PuzzleError::NoAspect)
}

pub fn combine(a: &str, b: &str, t: &mut Table) -> Option<&'static str> {
    let result = aspect::combine(a, b)?;
    let mut pools = t.pools.clone();
    let mut bonus = t.bonus.clone();
    charge(a, &mut pools, &mut bonus)?;
    charge(b, &mut pools, &mut bonus)?;
    *t.pools = pools;
    *t.bonus = bonus;
    t.discovered.insert(result.to_owned());
    Some(result)
}

impl Note {
    pub fn new(key: &str, tags: &AspectList, complexity: u8, dice: &mut dyn Dice) -> Note {
        let level = complexity.clamp(1, 3);
        let radius = 1 + i32::from(level);
        let mut grid: Vec<(Hex, Cell)> =
            area(radius).into_iter().map(|h| (h, Cell::Empty)).collect();
        let walk = ring(radius);
        let spacing = walk.len() as f64 / tags.len().max(1) as f64;
        for (i, (tag, _)) in tags.iter().enumerate() {
            let at = walk[((i as f64 * spacing).round() as usize).min(walk.len() - 1)];
            if let Some(slot) = grid.iter_mut().find(|(h, _)| *h == at) {
                slot.1 = Cell::Fixed(tag.to_owned());
            }
        }
        if level > 1 {
            let mut left = 2 * usize::from(level);
            let mut tries = 0;
            while left > 0 && tries < 10_000 {
                tries += 1;
                let i = dice.below(grid.len() as u32) as usize;
                if grid[i].1 != Cell::Empty || !blank_ok(&grid, grid[i].0) {
                    continue;
                }
                grid.remove(i);
                left -= 1;
            }
        }
        Note {
            key: key.to_owned(),
            copies: 0,
            complete: false,
            grid,
        }
    }

    pub fn cell(&self, at: Hex) -> Option<&Cell> {
        cell_at(&self.grid, at)
    }

    fn index(&self, at: Hex) -> Option<usize> {
        self.grid.iter().position(|(h, _)| *h == at)
    }

    pub fn place(
        &mut self,
        at: Hex,
        tag: &str,
        t: &mut Table,
        dice: &mut dyn Dice,
    ) -> Result<(), PuzzleError> {
        if self.complete {
            return Err(PuzzleError::Finished);
        }
        let i = self.index(at).ok_or(PuzzleError::NoHex)?;
        match self.grid[i].1 {
            Cell::Empty => {}
            Cell::Fixed(_) => return Err(PuzzleError::Fixed),
            Cell::Placed(_) => return Err(PuzzleError::Filled),
        }
        spend(tag, t, dice)?;
        self.grid[i].1 = Cell::Placed(tag.to_owned());
        self.check(t.discovered);
        Ok(())
    }

    pub fn remove(
        &mut self,
        at: Hex,
        t: &mut Table,
        dice: &mut dyn Dice,
    ) -> Result<bool, PuzzleError> {
        if self.complete {
            return Err(PuzzleError::Finished);
        }
        let i = self.index(at).ok_or(PuzzleError::NoHex)?;
        let tag = match &self.grid[i].1 {
            Cell::Placed(tag) => tag.clone(),
            Cell::Fixed(_) => return Err(PuzzleError::Fixed),
            Cell::Empty => return Err(PuzzleError::Empty),
        };
        self.grid[i].1 = Cell::Empty;
        let chance = if t.researcher2 {
            0.5
        } else if t.researcher1 {
            0.25
        } else {
            0.0
        };
        let refund = chance > 0.0 && dice.unit() < chance;
        if refund {
            *t.pools.entry(tag).or_insert(0) += 1;
        }
        self.check(t.discovered);
        Ok(refund)
    }

    pub fn check(&mut self, discovered: &BTreeSet<String>) -> bool {
        let fixed: Vec<Hex> = self
            .grid
            .iter()
            .filter(|(_, c)| matches!(c, Cell::Fixed(_)))
            .map(|(h, _)| *h)
            .collect();
        let Some(&start) = fixed.first() else {
            return false;
        };
        let mut reached = BTreeSet::from([start]);
        let mut stack = vec![start];
        while let Some(at) = stack.pop() {
            let Some(tag) = self.cell(at).and_then(Cell::tag) else {
                continue;
            };
            for n in at.neighbours() {
                if reached.contains(&n) {
                    continue;
                }
                if let Some(other) = self.cell(n).and_then(Cell::tag) {
                    if linked(tag, other, discovered) {
                        reached.insert(n);
                        stack.push(n);
                    }
                }
            }
        }
        if !fixed.iter().all(|h| reached.contains(h)) {
            return false;
        }
        self.grid
            .retain(|(h, c)| matches!(c, Cell::Fixed(_)) || reached.contains(h));
        self.complete = true;
        true
    }

    pub fn duplicate(&mut self, tags: &AspectList, t: &mut Table) -> bool {
        if !self.complete {
            return false;
        }
        let need: Vec<(&str, i32)> = tags.iter().map(|(tag, n)| (tag, n + self.copies)).collect();
        if need
            .iter()
            .any(|(tag, n)| t.pools.get(*tag).copied().unwrap_or(0) < *n)
        {
            return false;
        }
        for (tag, n) in need {
            *t.pools.entry(tag.to_owned()).or_insert(0) -= n;
        }
        self.copies += 1;
        true
    }
}
