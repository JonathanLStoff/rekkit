use crate::structures::lich_tower::{Wing, AIR, DIRS, LADDERS};
use crate::structures::{Part, Plan};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

type Cell = [i32; 3];

const PASSABLE: [&str; 10] = [
    "minecraft:air",
    "ladder",
    "vine",
    "torch",
    "cobweb",
    "dead_bush",
    "brown_mushroom",
    "pressure_plate",
    "door",
    "potted",
];
const CARVE: u32 = 20;
const RUNG: u32 = 30;
const ROUNDS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Open,
    Ladder,
    Soft,
    Floor,
    Hard,
}

#[derive(Clone, Copy)]
enum Goal {
    Stand(Cell),
    Beside(Cell),
}

struct Grid {
    size: i32,
    height: i32,
    cells: Vec<Kind>,
}

struct Move {
    to: Cell,
    cost: u32,
    open: Vec<Cell>,
    rungs: Vec<Cell>,
}

impl Grid {
    fn read(out: &Plan, w: &Wing) -> (Self, Vec<Cell>) {
        let mut grid = Self {
            size: w.size,
            height: w.height,
            cells: vec![Kind::Open; (w.size * w.size * w.height) as usize],
        };
        let mut found = Vec::new();
        for (pos, part) in &out.parts {
            let at = [pos[0] - w.x, pos[1] - w.y, pos[2] - w.z];
            let Some(i) = grid.index(at) else {
                continue;
            };
            let shell = at[0] == 0
                || at[2] == 0
                || at[0] == w.size - 1
                || at[2] == w.size - 1
                || at[1] == 0;
            grid.cells[i] = match part {
                Part::Set(b) if b.id == "minecraft:ladder" => Kind::Ladder,
                Part::Set(b) if PASSABLE.iter().any(|p| b.id.ends_with(p)) => Kind::Open,
                Part::Set(b) if shell || b.id == "minecraft:water" || b.id == "minecraft:lava" => {
                    Kind::Hard
                }
                Part::Set(_) if w.floors.contains(&at[1]) => Kind::Floor,
                Part::Set(_) => Kind::Soft,
                Part::Chest { .. } | Part::Spawner { .. } => {
                    found.push(at);
                    Kind::Hard
                }
                _ => continue,
            };
        }
        found.retain(|at| grid.get(*at) == Kind::Hard);
        found.sort_unstable();
        found.dedup();
        (grid, found)
    }

    fn settle(&mut self, out: &mut Plan, w: &Wing) {
        for y in 1..self.height {
            for z in 1..self.size - 1 {
                for x in 1..self.size - 1 {
                    let at = [x, y, z];
                    if self.get(at) != Kind::Ladder {
                        continue;
                    }
                    let block = self.rung_side(at).map_or(AIR, |d| LADDERS[(d + 3) % 4]);
                    if block == AIR {
                        self.put(at, Kind::Open);
                    }
                    w.at(out, x, y, z, block);
                }
            }
        }
    }

    fn index(&self, at: Cell) -> Option<usize> {
        let inside = (0..self.size).contains(&at[0])
            && (0..self.size).contains(&at[2])
            && (0..self.height).contains(&at[1]);
        inside.then(|| ((at[1] * self.size + at[2]) * self.size + at[0]) as usize)
    }

    fn get(&self, at: Cell) -> Kind {
        self.index(at).map_or(Kind::Hard, |i| self.cells[i])
    }

    fn put(&mut self, at: Cell, kind: Kind) {
        if let Some(i) = self.index(at) {
            self.cells[i] = kind;
        }
    }

    fn free(&self, at: Cell) -> bool {
        matches!(self.get(at), Kind::Open | Kind::Ladder)
    }

    fn inner(&self, at: Cell) -> bool {
        (1..self.size - 1).contains(&at[0]) && (1..self.size - 1).contains(&at[2])
    }

    fn rung_side(&self, at: Cell) -> Option<usize> {
        (0..4).find(|&d| {
            let wall = [at[0] + DIRS[d].0, at[1], at[2] + DIRS[d].1];
            !self.inner(wall) && self.get(wall) == Kind::Hard
        })
    }

    fn walk(&self, from: Cell, d: usize, dy: i32) -> Option<Move> {
        let to = [from[0] + DIRS[d].0, from[1] + dy, from[2] + DIRS[d].1];
        if !self.inner(to) {
            return None;
        }
        let below = [to[0], to[1] - 1, to[2]];
        if self.get(below) == Kind::Open && self.get(to) != Kind::Ladder {
            return None;
        }
        let top = from[1].max(to[1]) + 1;
        let mut need: Vec<Cell> = (to[1]..=top).map(|y| [to[0], y, to[2]]).collect();
        if dy > 0 {
            need.push([from[0], from[1] + 2, from[2]]);
        }
        self.clear(to, need, Vec::new())
    }

    fn climb(&self, from: Cell, dy: i32) -> Option<Move> {
        let to = [from[0], from[1] + dy, from[2]];
        if to[1] < 1 || to[1] + 1 >= self.height {
            return None;
        }
        let lower = if dy > 0 { from } else { to };
        let mut rungs = Vec::new();
        if self.get(lower) != Kind::Ladder {
            self.rung_side(lower)?;
            rungs.push(lower);
        }
        self.clear(to, vec![to, [to[0], to[1] + 1, to[2]]], rungs)
    }

    fn clear(&self, to: Cell, need: Vec<Cell>, rungs: Vec<Cell>) -> Option<Move> {
        let mut open = Vec::new();
        for at in need {
            match self.get(at) {
                Kind::Open | Kind::Ladder => {}
                Kind::Soft => open.push(at),
                Kind::Floor if !rungs.is_empty() || self.on_ladder(to) => open.push(at),
                _ => return None,
            }
        }
        let cost = 1 + CARVE * open.len() as u32 + RUNG * rungs.len() as u32;
        Some(Move {
            to,
            cost,
            open,
            rungs,
        })
    }

    fn on_ladder(&self, at: Cell) -> bool {
        self.get(at) == Kind::Ladder || self.get([at[0], at[1] - 1, at[2]]) == Kind::Ladder
    }

    fn stands(&self, at: Cell) -> bool {
        self.free(at)
            && self.free([at[0], at[1] + 1, at[2]])
            && (self.get(at) == Kind::Ladder || self.get([at[0], at[1] - 1, at[2]]) != Kind::Open)
    }

    fn moves(&self, from: Cell) -> Vec<Move> {
        let mut all = Vec::new();
        for d in 0..4 {
            all.extend((-3..=1).filter_map(|dy| self.walk(from, d, dy)));
        }
        all.extend([1, -1].into_iter().filter_map(|dy| self.climb(from, dy)));
        all
    }

    fn met(&self, goal: Goal, at: Cell) -> bool {
        match goal {
            Goal::Stand(to) => at == to,
            Goal::Beside(to) => {
                let up = to[1] - at[1];
                (at[0] - to[0]).abs() + (at[2] - to[2]).abs() == 1
                    && ((0..=1).contains(&up) || up == 2 && self.free([at[0], to[1], at[2]]))
            }
        }
    }

    fn reached(&self, entry: Cell) -> HashSet<Cell> {
        let mut seen = HashSet::from([entry]);
        let mut todo = vec![entry];
        while let Some(at) = todo.pop() {
            for m in self.moves(at) {
                let real = m.open.is_empty() && m.rungs.is_empty() && self.stands(m.to);
                if real && seen.insert(m.to) {
                    todo.push(m.to);
                }
            }
        }
        seen
    }

    fn route(&self, from: &HashSet<Cell>, goal: Goal) -> Option<Vec<Move>> {
        let mut best = vec![u32::MAX; self.cells.len()];
        let mut came: Vec<Option<(Cell, Move)>> = Vec::new();
        came.resize_with(self.cells.len(), || None);
        let mut starts: Vec<Cell> = from.iter().copied().collect();
        starts.sort_unstable();
        let mut heap = BinaryHeap::new();
        for at in starts {
            best[self.index(at)?] = 0;
            heap.push(Reverse((0, at)));
        }
        while let Some(Reverse((cost, at))) = heap.pop() {
            let here = self.index(at)?;
            if cost > best[here] {
                continue;
            }
            if self.met(goal, at) {
                let mut path = Vec::new();
                let mut now = here;
                while let Some((prev, m)) = came[now].take() {
                    path.push(m);
                    now = self.index(prev)?;
                }
                path.reverse();
                return Some(path);
            }
            for m in self.moves(at) {
                let next = cost + m.cost;
                let Some(i) = self.index(m.to) else {
                    continue;
                };
                if next < best[i] {
                    best[i] = next;
                    heap.push(Reverse((next, m.to)));
                    came[i] = Some((at, m));
                }
            }
        }
        None
    }
}

pub fn connect(out: &mut Plan, w: &Wing, entry: Cell) {
    let (mut grid, mut found) = Grid::read(out, w);
    grid.settle(out, w);
    let free = std::iter::once(entry)
        .chain(w.doors.iter().copied())
        .flat_map(|at| [at, [at[0], at[1] + 1, at[2]]]);
    for at in free {
        if !grid.free(at) {
            found.retain(|blocked| *blocked != at);
            grid.put(at, Kind::Open);
            w.at(out, at[0], at[1], at[2], AIR);
        }
    }
    let goals: Vec<Goal> = w
        .doors
        .iter()
        .map(|door| Goal::Stand(*door))
        .chain(found.into_iter().map(Goal::Beside))
        .collect();
    for _ in 0..ROUNDS {
        let mut whole = true;
        for goal in &goals {
            let reached = grid.reached(entry);
            if reached.iter().any(|at| grid.met(*goal, *at)) {
                continue;
            }
            whole = false;
            let Some(path) = grid.route(&reached, *goal) else {
                continue;
            };
            for m in path {
                for at in m.open {
                    grid.put(at, Kind::Open);
                    w.at(out, at[0], at[1], at[2], AIR);
                }
                for at in m.rungs {
                    if let Some(d) = grid.rung_side(at) {
                        grid.put(at, Kind::Ladder);
                        w.at(out, at[0], at[1], at[2], LADDERS[(d + 3) % 4]);
                    }
                }
            }
        }
        if whole {
            return;
        }
    }
}
