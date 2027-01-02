use crate::structures::lich_tower_paths as paths;
use crate::structures::lich_tower_roofs as roofs;
use crate::structures::lich_tower_rooms as rooms;
use crate::structures::{block, Block, Plan, Pos};
use crate::trees::{roll, Dice};

pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const MAIN_SIZE: i32 = 15;
const MAX_DEPTH: u32 = 3;

pub const AIR: Block = block("minecraft:air");
pub const COBBLE: Block = block("minecraft:cobblestone");
pub const PLANKS: Block = block("minecraft:birch_planks");
pub const OAK_PLANKS: Block = block("minecraft:oak_planks");
pub const GLASS: Block = block("minecraft:glass");
pub const FENCE: Block = block("minecraft:oak_fence");
pub const TORCH: Block = block("minecraft:torch");
pub const BRICKS: Block = block("minecraft:stone_bricks");
pub const IRON_BARS: Block = block("minecraft:iron_bars");
pub const SOUL_SAND: Block = block("minecraft:soul_sand");
pub const GRASS: Block = block("minecraft:grass_block");
pub const WATER: Block = Block {
    id: "minecraft:water",
    props: &[("level", "0")],
};
pub const LAVA: Block = Block {
    id: "minecraft:lava",
    props: &[("level", "0")],
};
pub const BIRCH_TRIM: Block = Block {
    id: "minecraft:birch_slab",
    props: &[("type", "bottom")],
};
pub const BIRCH_TOP: Block = Block {
    id: "minecraft:birch_slab",
    props: &[("type", "top")],
};
pub const BIRCH_DOUBLE: Block = Block {
    id: "minecraft:birch_slab",
    props: &[("type", "double")],
};
pub const BRICK_SLAB: Block = Block {
    id: "minecraft:stone_brick_slab",
    props: &[("type", "bottom")],
};
pub const STONE_SLAB: Block = Block {
    id: "minecraft:stone_slab",
    props: &[("type", "bottom")],
};
pub const STONE_DOUBLE: Block = Block {
    id: "minecraft:stone_slab",
    props: &[("type", "double")],
};

pub const OAK_STAIRS: [[Block; 4]; 2] = [
    [
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "north"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "east"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "south"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "west"), ("half", "bottom")],
        },
    ],
    [
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "north"), ("half", "top")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "east"), ("half", "top")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "south"), ("half", "top")],
        },
        Block {
            id: "minecraft:oak_stairs",
            props: &[("facing", "west"), ("half", "top")],
        },
    ],
];

pub const BIRCH_STAIRS: [[Block; 4]; 2] = [
    [
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "north"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "east"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "south"), ("half", "bottom")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "west"), ("half", "bottom")],
        },
    ],
    [
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "north"), ("half", "top")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "east"), ("half", "top")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "south"), ("half", "top")],
        },
        Block {
            id: "minecraft:birch_stairs",
            props: &[("facing", "west"), ("half", "top")],
        },
    ],
];

pub const LADDERS: [Block; 4] = [
    Block {
        id: "minecraft:ladder",
        props: &[("facing", "west")],
    },
    Block {
        id: "minecraft:ladder",
        props: &[("facing", "north")],
    },
    Block {
        id: "minecraft:ladder",
        props: &[("facing", "east")],
    },
    Block {
        id: "minecraft:ladder",
        props: &[("facing", "south")],
    },
];

pub const VINES: [Block; 4] = [
    Block {
        id: "minecraft:vine",
        props: &[("north", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("east", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("south", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("west", "true")],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Main,
    Wing,
    Hut,
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub parent: usize,
    pub open: Pos,
    pub lad: [i32; 2],
    pub base: i32,
    pub top: i32,
    pub child_wall: Pos,
    pub child_inner: Pos,
    pub role: Role,
}

#[derive(Clone, Copy, Debug)]
pub struct Bx {
    pub lo: Pos,
    pub hi: Pos,
    pub link: Option<Link>,
}

impl Bx {
    pub fn new(x: i32, y: i32, z: i32, sx: i32, sy: i32, sz: i32) -> Self {
        Self {
            lo: [x, y, z],
            hi: [x + sx - 1, y + sy - 1, z + sz - 1],
            link: None,
        }
    }

    pub fn hits(&self, other: &Bx) -> bool {
        (0..3).all(|i| self.lo[i] <= other.hi[i] && other.lo[i] <= self.hi[i])
    }
}

pub struct Wing {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub size: i32,
    pub height: i32,
    pub back: usize,
    pub open: [bool; 4],
    pub highest: i32,
    pub ladders: Vec<(i32, i32)>,
    pub floors: Vec<i32>,
    pub doors: Vec<Pos>,
    pub attached: bool,
    pub role: Role,
    pub depth: u32,
    pub own: usize,
    pub parent: usize,
}

impl Wing {
    pub fn new(x: i32, y: i32, z: i32, size: i32, height: i32, role: Role) -> Self {
        Self {
            x,
            y,
            z,
            size,
            height,
            back: 0,
            open: [false; 4],
            highest: 1,
            ladders: Vec::new(),
            floors: Vec::new(),
            doors: Vec::new(),
            attached: false,
            role,
            depth: 0,
            own: 0,
            parent: usize::MAX,
        }
    }

    pub fn bx(&self) -> Bx {
        Bx::new(self.x, self.y, self.z, self.size, self.height, self.size)
    }

    pub fn at(&self, out: &mut Plan, lx: i32, ly: i32, lz: i32, block: Block) {
        out.set([self.x + lx, self.y + ly, self.z + lz], block);
    }

    pub fn chest(&self, out: &mut Plan, lx: i32, ly: i32, lz: i32, table: &'static str) {
        out.chest([self.x + lx, self.y + ly, self.z + lz], table, "north");
    }

    pub fn spawner(&self, out: &mut Plan, lx: i32, ly: i32, lz: i32, mob: &'static str) {
        out.spawner([self.x + lx, self.y + ly, self.z + lz], mob);
    }

    pub fn blocked(&self, lx: i32, lz: i32) -> bool {
        self.ladders.contains(&(lx, lz)) || (0..4).any(|d| inside(d, self.size) == (lx, lz))
    }
}

pub struct Site {
    pub side: usize,
    pub t: i32,
    pub dest: i32,
    pub role: Role,
}

pub fn wall_cell(side: usize, t: i32, size: i32) -> (i32, i32) {
    match side {
        0 => (t, 0),
        1 => (size - 1, t),
        2 => (t, size - 1),
        _ => (0, t),
    }
}

pub fn inside(side: usize, size: i32) -> (i32, i32) {
    let (x, z) = wall_cell(side, size / 2, size);
    (x - DIRS[side].0, z - DIRS[side].1)
}

pub fn stone(dice: &mut dyn Dice) -> Block {
    match roll(dice, 100) {
        0..=4 => block("minecraft:infested_stone"),
        5..=34 => block("minecraft:mossy_stone_bricks"),
        35..=54 => block("minecraft:cracked_stone_bricks"),
        _ => BRICKS,
    }
}

pub fn wood(dice: &mut dyn Dice) -> Block {
    match roll(dice, 1000) {
        0..=99 => block("cracked_towerwood"),
        100..=199 => block("mossy_towerwood"),
        200..=224 => block("infested_towerwood"),
        _ => block("encased_towerwood"),
    }
}

fn origin(p: &Wing, side: usize, t: i32, size: i32, gap: i32) -> (i32, i32) {
    let half = size / 2;
    match side {
        0 => (p.x + t - half, p.z - gap - size),
        1 => (p.x + p.size + gap, p.z + t - half),
        2 => (p.x + t - half, p.z + p.size + gap),
        _ => (p.x - gap - size, p.z + t - half),
    }
}

fn bridge_box(p: &Wing, site: &Site, gap: i32) -> Bx {
    let (t, dest) = (site.t, site.dest);
    match site.side {
        0 => Bx::new(p.x + t - 1, dest, p.z - gap, 3, 3, gap),
        1 => Bx::new(p.x + p.size, dest, p.z + t - 1, gap, 3, 3),
        2 => Bx::new(p.x + t - 1, dest, p.z + p.size, 3, 3, gap),
        _ => Bx::new(p.x - gap, dest, p.z + t - 1, gap, 3, 3),
    }
}

fn fits(boxes: &[Bx], p: &Wing, site: &Site, size: i32, height: i32, gap: i32) -> bool {
    let (x, z) = origin(p, site.side, site.t, size, gap);
    let child = Bx::new(x, site.dest, z, size, height, size);
    boxes.iter().all(|o| !o.hits(&child))
        && (gap == 0 || boxes.iter().all(|o| !o.hits(&bridge_box(p, site, gap))))
}

pub fn attach(
    dice: &mut dyn Dice,
    out: &mut Plan,
    boxes: &mut Vec<Bx>,
    parent: &mut Wing,
    site: Site,
    size: i32,
    height: i32,
) -> bool {
    let height = if size == 3 && height > 10 {
        6 + roll(dice, 5)
    } else {
        height
    };
    if size < 3 || height < 6 {
        return false;
    }
    let mut gap = if site.role != Role::Hut && roll(dice, 6) == 0 {
        3
    } else {
        0
    };
    if !fits(boxes, parent, &site, size, height, gap) {
        if gap == 3 || roll(dice, 3) == 2 {
            return false;
        }
        gap = 3;
        if !fits(boxes, parent, &site, size, height, gap) {
            return false;
        }
    }
    let (x, z) = origin(parent, site.side, site.t, size, gap);
    let mut child = Wing::new(x, site.dest, z, size, height, site.role);
    child.back = (site.side + 2) % 4;
    child.open[child.back] = true;
    child.attached = parent.y + parent.height > site.dest + height;
    child.depth = parent.depth + 1;
    child.parent = parent.own;
    child.own = boxes.len();
    boxes.push(child.bx());
    let dy = site.dest + 1 - parent.y;
    let (px, pz) = wall_cell(site.side, site.t, parent.size);
    let (cx, cz) = wall_cell(child.back, child.size / 2, child.size);
    let (ux, uz) = inside(child.back, child.size);
    boxes[child.own].link = Some(Link {
        parent: parent.own,
        open: [parent.x + px, site.dest + 1, parent.z + pz],
        lad: [
            parent.x + px - DIRS[site.side].0,
            parent.z + pz - DIRS[site.side].1,
        ],
        base: parent.y + 1,
        top: site.dest + 1,
        child_wall: [x + cx, site.dest + 1, z + cz],
        child_inner: [x + ux, site.dest + 1, z + uz],
        role: site.role,
    });
    parent.open[site.side] = true;
    parent.highest = parent.highest.max(dy);
    for ly in [dy, dy + 1] {
        parent.at(out, px, ly, pz, AIR);
    }
    let (ix, iz) = (px - DIRS[site.side].0, pz - DIRS[site.side].1);
    for ly in 1..dy {
        parent.at(out, ix, ly, iz, LADDERS[(site.side + 3) % 4]);
    }
    parent.doors.push([ix, dy, iz]);
    if gap == 3 {
        bridge(out, parent, &site, gap);
    }
    if site.role == Role::Hut {
        for lx in 0..size {
            for lz in 0..size {
                out.set([x + lx, site.dest - 1, z + lz], COBBLE);
            }
        }
    }
    build(dice, out, boxes, &mut child);
    true
}

fn bridge(out: &mut Plan, p: &Wing, site: &Site, gap: i32) {
    let b = bridge_box(p, site, gap);
    let across_x = site.side.is_multiple_of(2);
    for x in b.lo[0]..=b.hi[0] {
        for z in b.lo[2]..=b.hi[2] {
            out.set([x, site.dest, z], BRICKS);
            let rail = if across_x {
                x == b.lo[0] || x == b.hi[0]
            } else {
                z == b.lo[2] || z == b.hi[2]
            };
            if rail {
                out.set([x, site.dest + 1, z], FENCE);
            }
        }
    }
}

fn walkway(out: &mut Plan, link: &Link) {
    let (from, to) = (link.open, link.child_wall);
    let (dx, dz) = ((to[0] - from[0]).signum(), (to[2] - from[2]).signum());
    let length = (to[0] - from[0]).abs() + (to[2] - from[2]).abs();
    for step in 1..length {
        let (x, z) = (from[0] + dx * step, from[2] + dz * step);
        out.set([x, from[1] - 1, z], BRICKS);
        out.set([x, from[1], z], AIR);
        out.set([x, from[1] + 1, z], AIR);
    }
}

pub fn build(dice: &mut dyn Dice, out: &mut Plan, boxes: &mut Vec<Bx>, w: &mut Wing) {
    shell(dice, out, w);
    windows(out, w);
    if w.role != Role::Main {
        let t = w.size - 2;
        for (lx, lz) in [(1, 1), (t, 1), (1, t), (t, t)] {
            w.at(out, lx, 1, lz, TORCH);
        }
    }
    rooms::decorate(dice, out, w);
    roofs::pick(dice, out, boxes, w);
    if w.role == Role::Wing {
        beard(dice, out, w);
        children(dice, out, boxes, w);
    }
    let (x, z) = inside(w.back, w.size);
    paths::connect(out, w, [x, 1, z]);
}

fn shell(dice: &mut dyn Dice, out: &mut Plan, w: &Wing) {
    let s = w.size;
    for lx in 0..s {
        for lz in 0..s {
            let edge = lx == 0 || lz == 0 || lx == s - 1 || lz == s - 1;
            w.at(out, lx, 0, lz, PLANKS);
            for ly in 1..w.height {
                let b = if !edge {
                    AIR
                } else if w.role == Role::Main {
                    stone(dice)
                } else {
                    wood(dice)
                };
                w.at(out, lx, ly, lz, b);
            }
        }
    }
    if w.role != Role::Main {
        let (x, z) = wall_cell(w.back, s / 2, s);
        w.at(out, x, 1, z, AIR);
        w.at(out, x, 2, z, AIR);
    }
}

fn windows(out: &mut Plan, w: &Wing) {
    if w.role == Role::Main {
        return;
    }
    let h = w.height;
    let mut levels = vec![2, 3];
    if h > 8 {
        levels.extend([h - 3, h - 4]);
    }
    for side in 0..4 {
        if w.open[side] {
            continue;
        }
        let (x, z) = wall_cell(side, w.size / 2, w.size);
        for &ly in &levels {
            w.at(out, x, ly, z, GLASS);
        }
    }
}

fn beard(dice: &mut dyn Dice, out: &mut Plan, w: &Wing) {
    let bs = w.size - 2;
    if bs < 3 {
        return;
    }
    let bh = bs / 2;
    for k in 0..bh {
        let y = k - bh;
        for lx in (1 + k)..=(w.size - 2 - k) {
            for lz in (1 + k)..=(w.size - 2 - k) {
                let b = stone(dice);
                if lx == 1 + k || lx == w.size - 2 - k || lz == 1 + k || lz == w.size - 2 - k {
                    w.at(out, lx, y, lz, b);
                }
            }
        }
    }
}

fn children(dice: &mut dyn Dice, out: &mut Plan, boxes: &mut Vec<Bx>, w: &mut Wing) {
    if w.size <= 4 || w.depth >= MAX_DEPTH {
        return;
    }
    let (s, h) = (w.size, w.height);
    for side in 0..4 {
        if side == w.back {
            continue;
        }
        let mut tries = vec![(s - 2, h - 4)];
        if s > 8 {
            tries.push((s - 4, h - 6));
        }
        tries.push((s - 6, h - 12));
        for (cs, ch) in tries {
            let site = Site {
                side,
                t: 2 + roll(dice, s - 4),
                dest: w.y + 2 + roll(dice, (h - 8).max(1)),
                role: Role::Wing,
            };
            if attach(dice, out, boxes, w, site, cs, ch) {
                break;
            }
        }
    }
}

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    plan_boxes(dice, out);
}

pub fn plan_boxes(dice: &mut dyn Dice, out: &mut Plan) -> Vec<Bx> {
    let height = 55 + roll(dice, 32);
    let mut main = Wing::new(0, 0, 0, MAIN_SIZE, height, Role::Main);
    let mut boxes = vec![main.bx(), Bx::new(5, 0, -4, 5, 4, 4)];
    for x in 0..MAIN_SIZE {
        for z in 0..MAIN_SIZE {
            out.set([x, -1, z], COBBLE);
        }
    }
    shell(dice, out, &main);
    roofs::pick(dice, out, &mut boxes, &main);

    for pass in 0..3 {
        let raise = [20, 10, 0][pass];
        for side in 0..4 {
            let mut dest = 2 + roll(dice, height - 8);
            if dest < height / 2 {
                dest += raise;
            }
            let want = if pass < 2 {
                21 + roll(dice, 10)
            } else {
                7 + roll(dice, 6)
            };
            let h = want.min(height - dest - 3);
            let sizes: &[i32] = if pass < 2 { &[9, 7] } else { &[5, 3] };
            for &s in sizes {
                let site = Site {
                    side,
                    t: 2 + roll(dice, MAIN_SIZE - 4),
                    dest,
                    role: Role::Wing,
                };
                if attach(dice, out, &mut boxes, &mut main, site, s, h) {
                    break;
                }
            }
        }
    }

    for (side, start, len) in [(1, 6, 8), (2, 1, 11), (3, 1, 8), (0, 3, 11)] {
        let site = Site {
            side,
            t: start + roll(dice, len),
            dest: 1 + roll(dice, 3),
            role: Role::Hut,
        };
        let size = 7 + 2 * roll(dice, 2);
        let hut_height = 11 + roll(dice, 10);
        attach(dice, out, &mut boxes, &mut main, site, size, hut_height);
    }

    for i in 0..16 {
        let side = i % 4;
        let h = 6 + roll(dice, 5);
        let dest = 2 + roll(dice, (height - 12).max(1));
        let first = if roll(dice, 3) == 0 { 5 } else { 3 };
        let sizes: &[i32] = if first == 5 { &[5, 3] } else { &[3] };
        for &s in sizes {
            let site = Site {
                side,
                t: 2 + roll(dice, MAIN_SIZE - 4),
                dest,
                role: Role::Wing,
            };
            if attach(dice, out, &mut boxes, &mut main, site, s, h) {
                break;
            }
        }
    }

    if height - main.highest > 15 {
        main.highest = height - 15;
    }
    crossings(dice, out, &main);
    let floor = lich_room(out, &main);
    spine(out, &main, floor + 1);
    main.at(out, 7, 1, 0, AIR);
    main.at(out, 7, 2, 0, AIR);
    main.floors.push(floor);
    paths::connect(out, &main, [7, 1, 1]);
    for link in boxes.iter().filter_map(|b| b.link) {
        walkway(out, &link);
    }
    boxes
}

fn crossings(dice: &mut dyn Dice, out: &mut Plan, m: &Wing) {
    let flights = m.highest / 5 - 2;
    let mut i = 2 + roll(dice, 2);
    while i < flights {
        crossing(dice, out, m, i);
        i += 1 + roll(dice, 5);
    }
}

fn crossing(dice: &mut dyn Dice, out: &mut Plan, m: &Wing, i: i32) {
    let y = 5 * i;
    for x in 2..=5 {
        m.at(out, x, y, 6, PLANKS);
    }
    let deck = if roll(dice, 2) == 0 {
        OAK_PLANKS
    } else {
        PLANKS
    };
    for x in 6..=8 {
        for z in 4..=10 {
            m.at(out, x, y, z, deck);
        }
    }
    for z in 3..=11 {
        m.at(out, 6, y + 1, z, BRICKS);
        m.at(out, 7, y + 1, z, AIR);
        m.at(out, 8, y + 1, z, BRICKS);
    }
    m.at(out, 6, y - 1, 11, FENCE);
    m.at(out, 8, y - 1, 3, FENCE);
    m.at(out, 5, y + 1, 11, BRICKS);
    m.at(out, 9, y + 1, 3, BRICKS);
    for dy in 1..=2 {
        m.at(out, 6, y + dy, 7, BRICKS);
        m.at(out, 8, y + dy, 7, BRICKS);
    }
    let mob = match roll(dice, 4) {
        0 | 1 => "minecraft:skeleton",
        2 => "minecraft:zombie",
        _ => "swarm_spider",
    };
    m.spawner(out, 7, y + 2, 7, mob);
}

fn lich_room(out: &mut Plan, m: &Wing) -> i32 {
    let r = (m.highest / 5) % 2;
    let at = |out: &mut Plan, x: i32, y: i32, z: i32, b: Block| {
        let (rx, rz) = if r == 1 { (14 - z, x) } else { (x, z) };
        m.at(out, rx, y, rz, b);
    };
    let fl = 2 + (m.highest / 5) * 5;
    let strip =
        |x: i32, z: i32| (x <= 2 && (6..=12).contains(&z)) || (x >= 12 && (3..=8).contains(&z));
    for x in 1..=13 {
        for z in 1..=13 {
            if !strip(x, z) {
                at(out, x, fl, z, PLANKS);
            }
        }
    }
    for x in 1..=2 {
        at(out, x, fl, 6, BIRCH_TOP);
    }
    for x in 12..=13 {
        at(out, x, fl, 8, BIRCH_TOP);
    }
    for x in 4..=10 {
        for z in 4..=10 {
            at(out, x, fl, z, GLASS);
        }
    }
    at(out, 4, fl, 4, PLANKS);
    at(out, 10, fl, 10, PLANKS);
    for x in 2..=3 {
        for z in 2..=3 {
            at(out, x, fl, z, GLASS);
        }
    }
    for x in 11..=12 {
        for z in 11..=12 {
            at(out, x, fl, z, GLASS);
        }
    }
    for (x, y, z) in [
        (3, fl + 1, 11),
        (3, fl + 1, 10),
        (3, fl + 2, 11),
        (11, fl + 1, 3),
        (11, fl + 1, 4),
        (11, fl + 2, 3),
    ] {
        at(out, x, y, z, AIR);
    }
    let c = MAIN_SIZE / 2;
    let ring: [(i32, i32); 12] = [
        (1, 0),
        (2, 0),
        (1, 1),
        (0, 1),
        (0, 2),
        (-1, 1),
        (-1, 0),
        (-2, 0),
        (-1, -1),
        (0, -1),
        (0, -2),
        (1, -1),
    ];
    for (dx, dz) in ring {
        at(out, c + dx, fl + 4, c + dz, FENCE);
    }
    for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        at(out, c + dx, fl + 5, c + dz, FENCE);
    }
    for (dx, dz) in [
        (2, 0),
        (1, 1),
        (0, 2),
        (-1, 1),
        (-2, 0),
        (-1, -1),
        (0, -2),
        (1, -1),
    ] {
        at(out, c + dx, fl + 5, c + dz, TORCH);
    }
    for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        at(out, c + dx, fl + 6, c + dz, TORCH);
    }
    for y in (fl + 5)..=(m.height - 2) {
        at(out, c, y, c, FENCE);
    }
    m.spawner(out, c, fl + 2, c, "lich");
    fl
}

fn spine(out: &mut Plan, m: &Wing, top: i32) {
    for y in 1..=top {
        m.at(out, 1, y, 6, LADDERS[2]);
    }
}
