use crate::structures::{block, Block, Part, Plan, Pos};
use crate::trees::{roll, Dice};

pub const OX: i32 = -50;
pub const OZ: i32 = -50;
const PITCH: i32 = 5;
pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const FACINGS: [&str; 4] = ["north", "east", "south", "west"];
const CAP_PROPS: &[(&str, &str)] = &[
    ("down", "true"),
    ("east", "true"),
    ("north", "true"),
    ("south", "true"),
    ("up", "true"),
    ("west", "true"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Exit,
    Collapse,
    Fountain,
    Spawner,
    Boss,
    Mushroom,
    Vault,
}

const AIR: Block = block("minecraft:air");
const STONE: Block = block("mazestone");
const BORDER: Block = block("mazestone_border");
const MOSAIC: Block = block("mazestone_mosaic");
const BRICK: Block = block("mazestone_brick");
const WATER: Block = Block {
    id: "minecraft:water",
    props: &[("level", "1")],
};
const LAVA: Block = Block {
    id: "minecraft:lava",
    props: &[("level", "1")],
};
const TORCH: Block = block("minecraft:torch");
const TNT: Block = block("minecraft:tnt");
const PLATE: Block = Block {
    id: "minecraft:oak_pressure_plate",
    props: &[("powered", "false")],
};
const IRON_BARS: Block = block("minecraft:iron_bars");
const GRAVEL: Block = block("minecraft:gravel");
const DIRT: Block = block("minecraft:dirt");
const ROOTS: Block = block("roots");
const MYCELIUM: Block = block("minecraft:mycelium");
const RED_PLANT: Block = block("minecraft:red_mushroom");
const BROWN_PLANT: Block = block("minecraft:brown_mushroom");
const RED_CAP: Block = Block {
    id: "minecraft:red_mushroom_block",
    props: CAP_PROPS,
};
const BROWN_CAP: Block = Block {
    id: "minecraft:brown_mushroom_block",
    props: CAP_PROPS,
};
const WIRE_EW: Block = Block {
    id: "minecraft:tripwire",
    props: &[
        ("attached", "true"),
        ("disarmed", "false"),
        ("east", "true"),
        ("north", "false"),
        ("powered", "false"),
        ("south", "false"),
        ("west", "true"),
    ],
};
const WIRE_NS: Block = Block {
    id: "minecraft:tripwire",
    props: &[
        ("attached", "true"),
        ("disarmed", "false"),
        ("east", "false"),
        ("north", "true"),
        ("powered", "false"),
        ("south", "true"),
        ("west", "false"),
    ],
};
const HOOK_W: Block = hook("west");
const HOOK_E: Block = hook("east");
const HOOK_N: Block = hook("north");
const HOOK_S: Block = hook("south");

const fn hook(facing: &'static str) -> Block {
    Block {
        id: "minecraft:tripwire_hook",
        props: match facing.as_bytes()[0] {
            b'w' => &[
                ("attached", "true"),
                ("facing", "west"),
                ("powered", "false"),
            ],
            b'e' => &[
                ("attached", "true"),
                ("facing", "east"),
                ("powered", "false"),
            ],
            b'n' => &[
                ("attached", "true"),
                ("facing", "north"),
                ("powered", "false"),
            ],
            _ => &[
                ("attached", "true"),
                ("facing", "south"),
                ("powered", "false"),
            ],
        },
    }
}

pub fn interior(cx: i32, cz: i32, ix: i32, iz: i32, y: i32) -> Pos {
    [OX + cx * PITCH + 1 + ix, y, OZ + cz * PITCH + 1 + iz]
}

#[derive(Clone, Copy)]
struct Frame {
    x: i32,
    z: i32,
    base: i32,
}

impl Frame {
    fn new(cell: (i32, i32), base: i32) -> Self {
        Self {
            x: OX + cell.0 * PITCH - 5,
            z: OZ + cell.1 * PITCH - 5,
            base,
        }
    }

    fn at(self, lx: i32, ly: i32, lz: i32) -> Pos {
        [self.x + lx, self.base + ly, self.z + lz]
    }

    fn set(self, plan: &mut Plan, lx: i32, ly: i32, lz: i32, b: Block) {
        plan.set(self.at(lx, ly, lz), b);
    }

    fn fill(self, plan: &mut Plan, lo: Pos, hi: Pos, b: Block) {
        plan.cuboid(
            self.at(lo[0], lo[1], lo[2]),
            self.at(hi[0], hi[1], hi[2]),
            Part::Set(b),
        );
    }

    fn ring(self, plan: &mut Plan, lo: i32, hi: i32, y0: i32, y1: i32, b: Block) {
        for ly in y0..=y1 {
            for lx in lo..=hi {
                for lz in lo..=hi {
                    if lx == lo || lx == hi || lz == lo || lz == hi {
                        self.set(plan, lx, ly, lz, b);
                    }
                }
            }
        }
    }

    fn chest(
        self,
        plan: &mut Plan,
        lx: i32,
        ly: i32,
        lz: i32,
        table: &'static str,
        facing: &'static str,
    ) {
        plan.chest(self.at(lx, ly, lz), table, facing);
    }
}

fn spread(lx: i32, lz: i32) -> i32 {
    let d = (f64::from(lx) - 7.5).hypot(f64::from(lz) - 7.5).max(1.0);
    ((7.0 / d).round() as i32).max(1)
}

pub fn decorate_room(
    dice: &mut dyn Dice,
    plan: &mut Plan,
    kind: Kind,
    cell: (i32, i32),
    base: i32,
) {
    let f = Frame::new(cell, base);
    f.fill(plan, [1, 1, 1], [14, 4, 14], AIR);
    f.fill(plan, [1, 0, 1], [14, 0, 14], BORDER);
    f.fill(plan, [2, 0, 2], [13, 0, 13], MOSAIC);
    match kind {
        Kind::Plain | Kind::Exit => {}
        Kind::Collapse => collapse(dice, plan, f),
        Kind::Fountain => {
            f.ring(plan, 5, 10, 1, 1, BORDER);
            f.fill(plan, [6, 1, 6], [9, 1, 9], WATER);
        }
        Kind::Spawner => spawner(plan, f),
        Kind::Boss => {
            mycelium(dice, plan, f);
            corners(plan, f);
            f.fill(plan, [5, 4, 5], [7, 5, 7], BROWN_CAP);
            f.fill(plan, [8, 4, 8], [10, 5, 10], RED_CAP);
            plan.mob(f.at(7, 1, 7), "minoshroom");
        }
        Kind::Mushroom => {
            mycelium(dice, plan, f);
            medium(plan, f, 5, 2, 9, RED_CAP);
            medium(plan, f, 5, 3, 9, RED_CAP);
            medium(plan, f, 9, 2, 5, RED_CAP);
            medium(plan, f, 6, 3, 4, BROWN_CAP);
            medium(plan, f, 10, 1, 9, BROWN_CAP);
        }
        Kind::Vault => vault(plan, f),
    }
}

fn collapse(dice: &mut dyn Dice, plan: &mut Plan, f: Frame) {
    for lx in 1..=13 {
        for lz in 1..=13 {
            let reach = spread(lx, lz);
            if roll(dice, reach) > 0 {
                let height = 1 + roll(dice, reach);
                for dy in 0..height.min(4) {
                    f.set(plan, lx, 1 + dy, lz, GRAVEL);
                }
            } else if roll(dice, reach) > 0 {
                f.set(plan, lx, 5, lz, DIRT);
                for dy in 1..=roll(dice, 5) {
                    f.set(plan, lx, 5 + dy, lz, ROOTS);
                }
            } else if roll(dice, reach + 1) > 0 {
                f.set(plan, lx, 5, lz, GRAVEL);
            }
        }
    }
}

fn mycelium(dice: &mut dyn Dice, plan: &mut Plan, f: Frame) {
    for lx in 1..=13 {
        for lz in 1..=13 {
            let reach = spread(lx, lz);
            if roll(dice, reach + 1) > 0 {
                f.set(plan, lx, 0, lz, MYCELIUM);
            }
            if roll(dice, reach) > 0 {
                let plant = if roll(dice, 2) == 0 {
                    RED_PLANT
                } else {
                    BROWN_PLANT
                };
                f.set(plan, lx, 1, lz, plant);
            }
        }
    }
}

type Corner = (Block, [[i32; 6]; 4], [i32; 3], &'static str);

fn corners(plan: &mut Plan, f: Frame) {
    let specs: [Corner; 4] = [
        (
            RED_CAP,
            [
                [1, 1, 1, 3, 1, 3],
                [1, 2, 1, 1, 3, 4],
                [2, 2, 1, 4, 3, 1],
                [1, 4, 1, 3, 4, 3],
            ],
            [3, 2, 3],
            "south",
        ),
        (
            RED_CAP,
            [
                [12, 1, 12, 14, 1, 14],
                [14, 2, 11, 14, 3, 14],
                [11, 2, 14, 14, 3, 14],
                [12, 4, 12, 14, 4, 14],
            ],
            [12, 2, 12],
            "north",
        ),
        (
            BROWN_CAP,
            [
                [1, 1, 12, 3, 1, 14],
                [1, 2, 11, 1, 3, 14],
                [2, 2, 14, 4, 3, 14],
                [1, 4, 12, 3, 4, 14],
            ],
            [3, 2, 12],
            "north",
        ),
        (
            BROWN_CAP,
            [
                [12, 1, 1, 14, 1, 3],
                [11, 2, 1, 14, 3, 1],
                [14, 2, 2, 14, 3, 4],
                [12, 4, 1, 14, 4, 3],
            ],
            [12, 2, 3],
            "south",
        ),
    ];
    for (b, boxes, chest, facing) in specs {
        for [x0, y0, z0, x1, y1, z1] in boxes {
            f.fill(plan, [x0, y0, z0], [x1, y1, z1], b);
        }
        f.chest(
            plan,
            chest[0],
            chest[1],
            chest[2],
            "chests/labyrinth_room",
            facing,
        );
    }
}

fn medium(plan: &mut Plan, f: Frame, mx: i32, my: i32, mz: i32, cap: Block) {
    for dx in -1..=1 {
        for dz in -1..=1 {
            f.set(plan, mx + dx, my, mz + dz, cap);
        }
    }
    for y in 1..my {
        f.set(plan, mx, y, mz, cap);
    }
}

fn spawner(plan: &mut Plan, f: Frame) {
    for (px, pz) in [(3, 3), (10, 3), (3, 10), (10, 10)] {
        for (x, z) in [(px, pz), (px + 2, pz), (px, pz + 2), (px + 2, pz + 2)] {
            f.fill(plan, [x, 1, z], [x, 4, z], BRICK);
        }
    }
    plan.spawner(f.at(4, 2, 4), "minotaur");
    f.chest(plan, 4, 2, 11, "chests/labyrinth_room", "north");
    f.chest(plan, 11, 2, 4, "chests/labyrinth_room", "north");
    f.set(plan, 11, 1, 11, PLATE);
    for (x, z) in [(10, 11), (11, 10), (11, 12), (12, 11)] {
        f.set(plan, x, 0, z, TNT);
    }
}

fn vault(plan: &mut Plan, f: Frame) {
    f.ring(plan, 4, 11, 1, 4, STONE);
    f.ring(plan, 5, 10, 2, 3, BORDER);
    f.fill(plan, [4, 1, 7], [4, 3, 8], AIR);
    f.fill(plan, [5, 2, 7], [5, 3, 8], AIR);
    f.chest(plan, 7, 2, 6, "chests/labyrinth_vault", "north");
    f.chest(plan, 8, 2, 9, "chests/labyrinth_vault", "south");
    f.chest(plan, 6, 2, 7, "chests/labyrinth_vault", "east");
    f.chest(plan, 9, 2, 8, "chests/labyrinth_vault", "west");
}

fn in_footprint(cell: (i32, i32), room: (i32, i32)) -> bool {
    (cell.0 - room.0).abs() <= 1 && (cell.1 - room.1).abs() <= 1
}

pub fn covered(cell: (i32, i32), rooms: &[((i32, i32), Kind)]) -> bool {
    rooms.iter().any(|&(room, _)| in_footprint(cell, room))
}

pub fn decorate_dead_end(
    dice: &mut dyn Dice,
    plan: &mut Plan,
    cell: (i32, i32),
    open: usize,
    base: i32,
    deep: bool,
) {
    let (cx, cz) = cell;
    let (dx, dz) = DIRS[open];
    let (bx, bz) = if dx == 0 {
        (1, if dz < 0 { 3 } else { 0 })
    } else {
        (if dx < 0 { 3 } else { 0 }, 1)
    };
    let back = interior(cx, cz, bx, bz, base + 1);
    let facing = FACINGS[open];
    match roll(dice, 8) {
        1 => plan.chest(back, "chests/labyrinth_dead_end", facing),
        2 => {
            plan.chest(back, "chests/labyrinth_dead_end", facing);
            trap(plan, cell, base, (bx, bz), (dx, dz));
        }
        3 => plan.set(interior(cx, cz, bx, bz, base + 2), TORCH),
        4 => plan.set(back, WATER),
        5 => plan.set(back, LAVA),
        7 => plan.set(back, if deep { BROWN_CAP } else { ROOTS }),
        _ => {}
    }
}

fn trap(plan: &mut Plan, cell: (i32, i32), base: i32, back: (i32, i32), dir: (i32, i32)) {
    let (cx, cz) = cell;
    let y = base + 1;
    if dir.0 == 0 {
        let row = back.1 + dir.1;
        plan.set(interior(cx, cz, 0, row, y), HOOK_W);
        plan.set(interior(cx, cz, 3, row, y), HOOK_E);
        plan.set(interior(cx, cz, 1, row, y), WIRE_EW);
        plan.set(interior(cx, cz, 2, row, y), WIRE_EW);
        plan.set(interior(cx, cz, 1, row, base), TNT);
        plan.set(interior(cx, cz, 2, row, base), TNT);
    } else {
        let col = back.0 + dir.0;
        plan.set(interior(cx, cz, col, 0, y), HOOK_N);
        plan.set(interior(cx, cz, col, 3, y), HOOK_S);
        plan.set(interior(cx, cz, col, 1, y), WIRE_NS);
        plan.set(interior(cx, cz, col, 2, y), WIRE_NS);
        plan.set(interior(cx, cz, col, 1, base), TNT);
        plan.set(interior(cx, cz, col, 2, base), TNT);
    }
}

pub fn decorate_corridor(
    dice: &mut dyn Dice,
    plan: &mut Plan,
    cell: (i32, i32),
    base: i32,
    deep: bool,
) {
    let (cx, cz) = cell;
    match roll(dice, 5) {
        2 => plan.set(interior(cx, cz, 1, 1, base + 1), IRON_BARS),
        4 => plan.set(
            interior(cx, cz, 2, 2, base + 1),
            if deep { BROWN_CAP } else { ROOTS },
        ),
        _ => {}
    }
}
