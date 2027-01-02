pub const NORTH: u8 = 1;
pub const SOUTH: u8 = 2;
pub const EAST: u8 = 4;
pub const WEST: u8 = 8;

pub const ENTRANCE: u8 = 1;
pub const KEY_ROOM: u8 = 6;
pub const NEST: u8 = 7;
pub const LIBRARY: u8 = 8;
pub const PASSAGE: u8 = 9;
pub const BOSS_FIRST: u8 = 2;
pub const BOSS_LAST: u8 = 5;

const SIDES: [(i32, i32, u8, u8); 4] = [
    (0, -1, NORTH, SOUTH),
    (0, 1, SOUTH, NORTH),
    (1, 0, EAST, WEST),
    (-1, 0, WEST, EAST),
];
const STAMP: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];
const SCATTER: [u8; 8] = [8, 10, 11, 11, 12, 12, 13, 14];

#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.word() % n as u64) as usize
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.word().is_multiple_of(n)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

pub fn dims(seed: u64) -> (usize, usize) {
    let mut rng = Rng::new(seed);
    (15 + 2 * rng.below(8), 15 + 2 * rng.below(8))
}

pub fn seed_for(world_seed: i64, portal: (i32, i32)) -> u64 {
    let mix = (u64::from(portal.0 as u32) << 32) | u64::from(portal.1 as u32);
    Rng::new(world_seed as u64 ^ mix).word()
}

pub fn origin(portal: (i32, i32), w: usize, h: usize) -> (i32, i32) {
    (portal.0 - (1 + w as i32 / 2), portal.1 - (1 + h as i32 / 2))
}

pub fn entrance(w: usize, h: usize) -> (usize, usize) {
    (1 + w / 2, 1 + h / 2)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maze {
    pub w: usize,
    pub h: usize,
    cells: Vec<i32>,
}

impl Maze {
    fn at(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }

    pub fn walls(&self, x: usize, y: usize) -> u8 {
        (self.cells[self.at(x, y)] & 0xF) as u8
    }

    pub fn feature(&self, x: usize, y: usize) -> u8 {
        ((self.cells[self.at(x, y)] >> 8) & 0xFF) as u8
    }

    pub fn packed(&self, x: usize, y: usize) -> u16 {
        self.cells[self.at(x, y)] as u16
    }

    pub fn cells_where(&self, keep: impl Fn(u8) -> bool) -> Vec<(usize, usize)> {
        (0..self.h)
            .flat_map(|y| (0..self.w).map(move |x| (x, y)))
            .filter(|&(x, y)| keep(self.feature(x, y)))
            .collect()
    }

    pub fn reachable(&self, from: (usize, usize)) -> Vec<bool> {
        let mut seen = vec![false; self.w * self.h];
        let mut queue = vec![from];
        seen[self.at(from.0, from.1)] = true;
        while let Some((x, y)) = queue.pop() {
            for (dx, dy, bit, _) in SIDES {
                if self.walls(x, y) & bit == 0 {
                    continue;
                }
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                let i = self.at(nx, ny);
                if !seen[i] {
                    seen[i] = true;
                    queue.push((nx, ny));
                }
            }
        }
        seen
    }
}

struct Grid {
    w: usize,
    h: usize,
    v: Vec<i32>,
    rng: Rng,
}

impl Grid {
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h)
            .then(|| y as usize * self.w + x as usize)
    }

    fn get(&self, x: i32, y: i32) -> i32 {
        self.at(x, y).map_or(i32::MIN, |i| self.v[i])
    }

    fn interior(&self, x: i32, y: i32) -> bool {
        x >= 1 && y >= 1 && x <= self.w as i32 - 2 && y <= self.h as i32 - 2
    }

    fn free(&self, x: i32, y: i32) -> bool {
        self.interior(x, y) && self.get(x, y) == 0
    }

    fn set(&mut self, x: i32, y: i32, value: i32) {
        if let Some(i) = self.at(x, y) {
            self.v[i] = value;
        }
    }

    fn tag(&mut self, x: i32, y: i32, feature: u8) {
        if let Some(i) = self.at(x, y) {
            self.v[i] |= i32::from(feature) << 8;
        }
    }

    fn join(&mut self, x: i32, y: i32, dx: i32, dy: i32, mine: u8, theirs: u8) {
        if let Some(i) = self.at(x, y) {
            self.v[i] |= i32::from(mine);
        }
        if let Some(j) = self.at(x + dx, y + dy) {
            self.v[j] |= i32::from(theirs);
        }
    }
}

fn generate(seed: u64, w: usize, h: usize) -> Option<Vec<i32>> {
    let mut g = Grid {
        w,
        h,
        v: vec![0; w * h],
        rng: Rng::new(seed),
    };
    let (wi, hi) = (w as i32, h as i32);
    let (bx, by) = match g.rng.below(4) {
        0 => (0, 0),
        1 => (wi - 2, hi - 2),
        2 => (wi - 2, 0),
        _ => (0, hi - 2),
    };
    let base: Vec<(i32, i32)> = STAMP.iter().map(|&(dx, dy)| (bx + dx, by + dy)).collect();
    for (i, &(x, y)) in base.iter().enumerate() {
        g.set(x, y, (i32::from(BOSS_FIRST) + i as i32) << 8);
    }
    let (sx, sy) = (1 + wi / 2, 1 + hi / 2);
    g.set(sx, sy, i32::from(ENTRANCE) << 8);

    for _ in 0..(w + h) / 4 {
        let side = 1 + g.rng.below(3) as i32;
        let (x0, y0) = (g.rng.below(w) as i32, g.rng.below(h) as i32);
        for x in x0..x0 + side {
            for y in y0..y0 + side {
                if g.get(x, y) == 0 {
                    g.set(x, y, -1);
                }
            }
        }
    }

    let mut first = SIDES;
    g.rng.shuffle(&mut first);
    let &(dx, dy, mine, theirs) = first
        .iter()
        .find(|(dx, dy, _, _)| g.free(sx + dx, sy + dy))?;
    g.join(sx, sy, dx, dy, mine, theirs);
    let mut frontier = vec![(sx + dx, sy + dy)];
    while !frontier.is_empty() {
        let n = frontier.len();
        let r = g.rng.below(100);
        let pick = if r < 45 {
            n - 1
        } else if r < 90 {
            g.rng.below(n)
        } else {
            0
        };
        let (cx, cy) = frontier[pick];
        let mut options = SIDES;
        g.rng.shuffle(&mut options);
        match options
            .iter()
            .find(|(dx, dy, _, _)| g.free(cx + dx, cy + dy))
        {
            Some(&(dx, dy, mine, theirs)) => {
                g.join(cx, cy, dx, dy, mine, theirs);
                frontier.push((cx + dx, cy + dy));
            }
            None => {
                frontier.remove(pick);
            }
        }
    }

    for &(dx, dy, mine, theirs) in &SIDES {
        let (nx, ny) = (sx + dx, sy + dy);
        if g.interior(nx, ny) && g.get(nx, ny) > 0 && g.rng.one_in(2) {
            g.join(sx, sy, dx, dy, mine, theirs);
        }
    }

    let mut joins = Vec::new();
    for &(x, y) in &base {
        for &(dx, dy, mine, theirs) in &SIDES {
            let (nx, ny) = (x + dx, y + dy);
            if base.contains(&(nx, ny)) || !g.interior(nx, ny) {
                continue;
            }
            let v = g.get(nx, ny);
            if v > 0 && v >> 8 == 0 {
                joins.push((x, y, dx, dy, mine, theirs));
            }
        }
    }
    if joins.is_empty() {
        return None;
    }
    let (x, y, dx, dy, mine, theirs) = joins[g.rng.below(joins.len())];
    g.join(x, y, dx, dy, mine, theirs);

    let mut dead: Vec<(i32, i32)> = (0..hi)
        .flat_map(|y| (0..wi).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let v = g.get(x, y);
            v > 0 && v >> 8 == 0 && (v & 0xF).count_ones() == 1
        })
        .collect();
    if dead.is_empty() {
        return None;
    }
    g.rng.shuffle(&mut dead);
    let (kx, ky) = dead[0];
    g.tag(kx, ky, KEY_ROOM);
    let rest = dead.len() - 1;
    for &(x, y) in dead.iter().skip(1).take(rest / 2) {
        let feature = NEST + g.rng.below(3) as u8;
        g.tag(x, y, feature);
    }

    for y in 0..hi {
        for x in 0..wi {
            let v = g.get(x, y);
            if v > 0 && v >> 8 == 0 && v & 0xF != 0 && g.rng.one_in(25) {
                let feature = SCATTER[g.rng.below(SCATTER.len())];
                g.tag(x, y, feature);
            }
        }
    }

    g.v.iter_mut().filter(|v| **v < 0).for_each(|v| *v = 0);
    Some(g.v)
}

pub fn build(seed: u64, w: usize, h: usize) -> Option<Maze> {
    (0..256u64)
        .find_map(|k| generate(seed.wrapping_add(k), w, h))
        .map(|cells| Maze { w, h, cells })
}
