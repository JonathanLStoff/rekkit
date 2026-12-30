use crate::world::{Cell, Pos, View};

const AIR: &str = "minecraft:air";
const SPECTRAL: &str = "blood_magic:spectral_container";
const ENCHANTER: &str = "blood_magic:glyph_of_the_adept_enchanter";
const ARCANE: &str = "blood_magic:glyph_of_arcane_potential";
const STABILITY: &str = "blood_magic:stability_glyph";

pub const RANGE: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Structure {
    pub stability: i32,
    pub enchantability: i32,
    pub enchantment_level: i32,
}

pub fn check(view: &dyn View, pos: Pos, range: i32, offset: [i32; 3]) -> Structure {
    let n = (2 * range + 1) as usize;
    let start = [0, 1, 2].map(|a| range + offset[a]);
    if start.iter().any(|&v| v < 0 || v >= n as i32) {
        return Structure::default();
    }
    let start = start.map(|v| v as usize);

    let mut state = vec![0i8; n * n * n];
    state[slot(start, n)] = 1;
    let mut open = vec![start];
    while let Some(c) = open.pop() {
        for d in around(c, n) {
            if state[slot(d, n)] != 0 {
                continue;
            }
            let Some(cell) = view.block(world(pos, range, d)) else {
                return Structure::default();
            };
            if !passable(&cell) {
                state[slot(d, n)] = -1;
                continue;
            }
            if d.iter().any(|&v| v == 0 || v == n - 1) {
                return Structure::default();
            }
            state[slot(d, n)] = 1;
            open.push(d);
        }
    }

    let mut out = Structure::default();
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let c = [i, j, k];
                if state[slot(c, n)] != -1 {
                    continue;
                }
                let face = around(c, n)
                    .into_iter()
                    .filter(|&d| state[slot(d, n)] == 1)
                    .count() as i32;
                let Some(cell) = view.block(world(pos, range, c)) else {
                    return Structure::default();
                };
                match cell.id.as_str() {
                    ENCHANTER => {
                        out.stability -= face * 10;
                        out.enchantability += 1;
                    }
                    ARCANE => {
                        out.stability -= face * 20;
                        out.enchantment_level += 1;
                    }
                    STABILITY => out.stability += face * 2,
                    _ => out.stability += face,
                }
            }
        }
    }
    out
}

fn passable(cell: &Cell) -> bool {
    cell.id == AIR || cell.id == SPECTRAL
}

fn slot(c: [usize; 3], n: usize) -> usize {
    (c[0] * n + c[1]) * n + c[2]
}

fn world(pos: Pos, range: i32, c: [usize; 3]) -> Pos {
    [0, 1, 2].map(|a| pos[a] - range + c[a] as i32)
}

fn around(c: [usize; 3], n: usize) -> Vec<[usize; 3]> {
    let mut out = Vec::with_capacity(6);
    for axis in 0..3 {
        if c[axis] > 0 {
            let mut d = c;
            d[axis] -= 1;
            out.push(d);
        }
        if c[axis] + 1 < n {
            let mut d = c;
            d[axis] += 1;
            out.push(d);
        }
    }
    out
}
