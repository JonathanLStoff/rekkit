use crate::structures::{block, Block, Plan, Pos};
use crate::trees::Dice;

pub const EVEN_BIAS: i32 = 1;
pub const ODD_BIAS: i32 = 3;
const PITCH: i32 = EVEN_BIAS + ODD_BIAS;
const TORCH_RARITY: f64 = 0.75;

pub struct Maze {
    width: i32,
    depth: i32,
    raw: Vec<u8>,
}

fn span(raw: i32) -> (i32, i32) {
    if raw % 2 == 1 {
        ((raw / 2) * PITCH + EVEN_BIAS, ODD_BIAS)
    } else {
        ((raw / 2) * PITCH, EVEN_BIAS)
    }
}

impl Maze {
    pub fn carve(dice: &mut dyn Dice, width: i32, depth: i32) -> Self {
        let cells = ((2 * width + 1) * (2 * depth + 1)) as usize;
        let mut maze = Self {
            width,
            depth,
            raw: vec![0; cells],
        };
        maze.set_raw(1, 1, 1);
        let mut stack = vec![(0, 0)];
        while let Some(&(x, z)) = stack.last() {
            let mut open = Vec::with_capacity(4);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if (0..width).contains(&nx)
                    && (0..depth).contains(&nz)
                    && maze.get_raw(2 * nx + 1, 2 * nz + 1) == 0
                {
                    open.push((nx, nz));
                }
            }
            if open.is_empty() {
                stack.pop();
                continue;
            }
            let (nx, nz) = open[dice.below(open.len() as u32) as usize];
            maze.set_raw(x + nx + 1, z + nz + 1, 2);
            maze.set_raw(2 * nx + 1, 2 * nz + 1, 1);
            stack.push((nx, nz));
        }
        maze
    }

    pub fn open(&self, x: i32, z: i32, dir: usize) -> bool {
        let (dx, dz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][dir];
        self.get_raw(2 * x + 1 + dx, 2 * z + 1 + dz) != 0
    }

    fn get_raw(&self, rx: i32, rz: i32) -> u8 {
        self.raw[(rz * (2 * self.width + 1) + rx) as usize]
    }

    fn set_raw(&mut self, rx: i32, rz: i32, value: u8) {
        let index = (rz * (2 * self.width + 1) + rx) as usize;
        self.raw[index] = value;
    }

    pub fn cell_center(&self, x: i32, z: i32) -> Pos {
        let mid = EVEN_BIAS + ODD_BIAS / 2;
        [x * PITCH + mid, 0, z * PITCH + mid]
    }

    pub fn render(
        &self,
        dice: &mut dyn Dice,
        plan: &mut Plan,
        wall: Block,
        torch: Block,
        tall: i32,
    ) {
        let air = block("minecraft:air");
        let cols = 2 * self.width + 1;
        let rows = 2 * self.depth + 1;
        for rz in 0..rows {
            for rx in 0..cols {
                let (x0, sx) = span(rx);
                let (z0, sz) = span(rz);
                let solid = self.get_raw(rx, rz) == 0;
                let fill = match (solid, rx % 2 == 1 && rz % 2 == 1) {
                    (true, true) => None,
                    (true, false) => Some(wall),
                    (false, _) => Some(air),
                };
                if let Some(b) = fill {
                    for x in x0..x0 + sx {
                        for z in z0..z0 + sz {
                            for y in 0..tall {
                                plan.set([x, y, z], b);
                            }
                        }
                    }
                }
            }
        }
        for i in 0..=self.width {
            for j in 0..=self.depth {
                let (rx, rz) = (2 * i, 2 * j);
                if rx == 0
                    || rz == 0
                    || rx == cols - 1
                    || rz == rows - 1
                    || self.get_raw(rx, rz) != 0
                {
                    continue;
                }
                let east_west = self.get_raw(rx - 1, rz) != 0 || self.get_raw(rx + 1, rz) != 0;
                let north_south = self.get_raw(rx, rz - 1) != 0 || self.get_raw(rx, rz + 1) != 0;
                if east_west && north_south && tall > 1 && dice.unit() < TORCH_RARITY {
                    plan.set([i * PITCH, 1, j * PITCH], torch);
                }
            }
        }
    }
}
