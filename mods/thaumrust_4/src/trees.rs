use std::collections::BTreeMap;

pub type Pos = [i32; 3];

pub type Tree = Vec<(Pos, Piece)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Log(u8),
    NodeLog,
    Leaves(u8),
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
    fn cell(&self, offset: Pos) -> Cell;
}

pub trait Dice {
    fn below(&mut self, bound: u32) -> u32;

    fn unit(&mut self) -> f64 {
        f64::from(self.below(1 << 24)) / f64::from(1 << 24)
    }
}

fn roll(dice: &mut dyn Dice, bound: i32) -> i32 {
    dice.below(bound.max(1) as u32) as i32
}

fn free(cell: Cell) -> bool {
    matches!(cell, Cell::Air | Cell::Leaves | Cell::Plant)
}

const DIAGONALS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

pub fn silverwood(
    view: &dyn View,
    dice: &mut dyn Dice,
    min_height: i32,
    spread: i32,
) -> Option<Tree> {
    let height = min_height + roll(dice, spread);
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    for dy in 1..=height + 1 {
        let radius = if dy >= height { 3 } else { 1 };
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dz * dz <= radius * radius && !free(view.cell([dx, dy, dz])) {
                    return None;
                }
            }
        }
    }

    let mut tree = BTreeMap::new();
    let top = height - 5;
    let crown_end = height + 3 + roll(dice, 3);
    for y in top..=crown_end {
        let centre = y.clamp(height - 3, height);
        let limit = 10 + roll(dice, 8);
        for dx in -4..=4 {
            for dz in -4..=4 {
                let d = dx * dx + (y - centre) * (y - centre) + dz * dz;
                let at = [dx, y, dz];
                if d <= limit && free(view.cell(at)) {
                    tree.insert(at, Piece::Leaves(1));
                }
            }
        }
    }

    for y in 0..height {
        for at in [[0, y, 0], [1, y, 0], [-1, y, 0], [0, y, 1], [0, y, -1]] {
            tree.insert(at, Piece::Log(1));
        }
    }
    let mut chance = height * 3 / 2;
    let mut skip = false;
    for y in 0..height {
        if skip {
            skip = false;
        } else if roll(dice, chance) == 0 {
            tree.insert([0, y, 0], Piece::NodeLog);
            chance += height;
            skip = true;
        }
    }

    for (sx, sz) in DIAGONALS {
        tree.insert([sx, 0, sz], Piece::Log(1));
    }
    for at in [[2, 0, 0], [-2, 0, 0], [2, -1, 0], [-2, -1, 0]] {
        tree.insert(at, Piece::Log(5));
    }
    for at in [[0, 0, 2], [0, 0, -2], [0, -1, 2], [0, -1, -2]] {
        tree.insert(at, Piece::Log(9));
    }

    for y in 0..height {
        for (sx, sz) in DIAGONALS {
            if roll(dice, 3) == 0 {
                tree.insert([sx, y + 1, sz], Piece::Log(1));
            }
        }
    }
    for y in [height - 5, height - 4] {
        for (sx, sz) in DIAGONALS {
            if roll(dice, 3) == 0 {
                tree.insert([sx, y, sz], Piece::Log(1));
            }
        }
    }

    Some(tree.into_iter().collect())
}

pub fn greatwood(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    let limit = 11 + roll(dice, 11);
    let height = ((f64::from(limit) * 0.618) as i32).min(limit - 1);
    let footing = (-1..=1)
        .flat_map(|ox| (-1..=1).map(move |oz| (ox, oz)))
        .find(|&(ox, oz)| {
            (0..2).all(|x| (0..2).all(|z| view.cell([ox + x, -1, oz + z]) == Cell::Soil))
        })?;
    let mut tree = BTreeMap::new();
    let (ox, oz) = footing;
    for x in 0..2 {
        for z in 0..2 {
            for y in 0..=height {
                let at = [ox + x, y, oz + z];
                if !free(view.cell(at)) {
                    return None;
                }
                tree.insert(at, Piece::Log(0));
            }
        }
    }
    grow(view, dice, &mut tree, [ox, 0, oz], limit, 1.2);
    grow(view, dice, &mut tree, [ox, height, oz], limit, 1.66);
    Some(tree.into_iter().collect())
}

fn grow(
    view: &dyn View,
    dice: &mut dyn Dice,
    tree: &mut BTreeMap<Pos, Piece>,
    base: Pos,
    limit: i32,
    scale: f64,
) {
    let lf = f64::from(limit);
    let count = ((1.382 + (0.9 * lf / 13.0).powi(2)) as i32).max(1);
    let radius = lf / 2.0;
    let centre = lf * 0.6;
    let floor = (0.3 * lf) as i32;
    for y in (floor..=limit - 4).rev() {
        let rel = f64::from(y) - centre;
        let layer = if rel.abs() >= radius {
            0.0
        } else {
            (radius * radius - rel * rel).sqrt()
        };
        for _ in 0..count {
            let r = scale * layer * (0.328 + dice.unit());
            let angle = dice.unit() * std::f64::consts::TAU;
            let nx = ((r * angle.cos()).round() as i32).clamp(-12, 12);
            let nz = ((r * angle.sin()).round() as i32).clamp(-12, 12);
            let limb = if nx.abs() >= nz.abs() { 4 } else { 8 };
            let node = [base[0] + nx, base[1] + y, base[2] + nz];
            let steps = nx.abs().max(nz.abs());
            if y as f64 >= 0.2 * lf {
                for t in 1..=steps {
                    let at = [
                        base[0] + nx * t / steps,
                        base[1] + y,
                        base[2] + nz * t / steps,
                    ];
                    if free(view.cell(at)) {
                        tree.entry(at).or_insert(Piece::Log(limb));
                    }
                }
            }
            for (layer_index, disc) in [2, 3, 3, 2].into_iter().enumerate() {
                let ly = node[1] + layer_index as i32;
                for dx in -disc..=disc {
                    for dz in -disc..=disc {
                        if dx * dx + dz * dz <= disc * disc {
                            let at = [node[0] + dx, ly, node[2] + dz];
                            if free(view.cell(at)) {
                                tree.entry(at).or_insert(Piece::Leaves(0));
                            }
                        }
                    }
                }
            }
        }
    }
}
