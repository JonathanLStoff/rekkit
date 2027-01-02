use crate::structures::{block, Block, Plan};
use crate::trees::Dice;

const HALF: i32 = 46;
const LAST: i32 = 93;

const SLAB_BOTTOM: Block = Block {
    id: "minecraft:stone_slab",
    props: &[("type", "bottom")],
};
const SLAB_TOP: Block = Block {
    id: "minecraft:stone_slab",
    props: &[("type", "top")],
};
const SLAB_DOUBLE: Block = Block {
    id: "minecraft:stone_slab",
    props: &[("type", "double")],
};
const CAP: Block = Block {
    id: "minecraft:stone_brick_slab",
    props: &[("type", "top")],
};
const BRICKS: [Block; 3] = [
    block("minecraft:stone_bricks"),
    block("minecraft:mossy_stone_bricks"),
    block("minecraft:cracked_stone_bricks"),
];
const GRASS: Block = block("minecraft:grass_block");
const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const VINES: [Block; 4] = [
    Block {
        id: "minecraft:vine",
        props: &[("south", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("west", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("north", "true")],
    },
    Block {
        id: "minecraft:vine",
        props: &[("east", "true")],
    },
];
const NAGA: [Block; 16] = [
    Block {
        id: "nagastone",
        props: &[("shape", "0")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "1")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "2")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "3")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "4")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "5")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "6")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "7")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "8")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "9")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "10")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "11")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "12")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "13")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "14")],
    },
    Block {
        id: "nagastone",
        props: &[("shape", "15")],
    },
];

const ACCENT_X: [[i32; 3]; 23] = [
    [-1, -1, -1],
    [-1, -1, -1],
    [11, 14, 7],
    [12, -1, 3],
    [12, -1, -1],
    [10, 14, 7],
    [-1, -1, 12],
    [11, 14, 6],
    [12, -1, -1],
    [10, 14, 7],
    [-1, -1, 12],
    [14, 14, 6],
    [-1, -1, -1],
    [14, 14, 7],
    [-1, -1, 12],
    [11, 14, 6],
    [12, -1, -1],
    [10, 14, 7],
    [-1, -1, 12],
    [11, 14, 6],
    [12, -1, -1],
    [12, -1, 2],
    [10, 14, 6],
];

const ACCENT_Z: [[i32; 3]; 23] = [
    [-1, -1, -1],
    [-1, -1, -1],
    [9, 14, 5],
    [13, -1, 1],
    [13, -1, -1],
    [8, 14, 5],
    [-1, -1, 13],
    [9, 14, 4],
    [13, -1, -1],
    [8, 14, 5],
    [-1, -1, 13],
    [14, 14, 4],
    [-1, -1, -1],
    [14, 14, 5],
    [-1, -1, 13],
    [9, 14, 4],
    [13, -1, -1],
    [8, 14, 5],
    [-1, -1, 13],
    [9, 14, 4],
    [13, -1, -1],
    [13, -1, 0],
    [8, 14, 4],
];

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    floor(dice, out);
    walls(dice, out);
    pillars(dice, out);
    out.set([47, 2, 47], block("naga_spawner"));
}

fn floor(dice: &mut dyn Dice, out: &mut Plan) {
    for c in 0..=LAST {
        for d in 0..=LAST {
            let (x, z) = (c - HALF, d - HALF);
            if dice.below(3) == 0 {
                out.set([x, 0, z], SLAB_DOUBLE);
                if dice.below(20) == 0 {
                    out.set([x, 1, z], SLAB_BOTTOM);
                }
            } else {
                out.set([x, 0, z], GRASS);
            }
        }
    }
}

fn walls(dice: &mut dyn Dice, out: &mut Plan) {
    for c in 0..=LAST {
        let edges = [
            (c, 0, &ACCENT_X),
            (c, LAST, &ACCENT_X),
            (0, c, &ACCENT_Z),
            (LAST, c, &ACCENT_Z),
        ];
        for (cx, cz, rows) in edges {
            let (x, z) = (cx - HALF, cz - HALF);
            for y in 0..=3 {
                out.set([x, y, z], BRICKS[dice.below(3) as usize]);
            }
            out.set([x, 4, z], CAP);
            for (i, &meta) in rows[(c % 23) as usize].iter().enumerate() {
                if meta >= 0 {
                    out.set([x, i as i32 + 1, z], NAGA[meta as usize]);
                }
            }
        }
    }
}

fn pillars(dice: &mut dyn Dice, out: &mut Plan) {
    for _ in 0..20 {
        let x = dice.below(89) as i32 + 2 - HALF;
        let z = dice.below(89) as i32 + 2 - HALF;
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx != 0 || dz != 0 {
                    out.set([x + dx, 1, z + dz], SLAB_BOTTOM);
                }
                let cap = if dx == 0 && dz == 0 {
                    SLAB_TOP
                } else {
                    SLAB_BOTTOM
                };
                out.set([x + dx, 10, z + dz], cap);
            }
        }
        for k in 0..8 {
            let y = 2 + k;
            out.set([x, y, z], BRICKS[dice.below(3) as usize]);
            if k == 0 {
                continue;
            }
            if dice.below(2) == 0 {
                let side = dice.below(4) as usize;
                let (dx, dz) = SIDES[side];
                out.set([x + dx, y, z + dz], VINES[side]);
            } else if dice.below(4) == 0 {
                let (dx, dz) = SIDES[dice.below(4) as usize];
                out.set([x + dx, y, z + dz], block("firefly"));
            }
        }
    }
}
