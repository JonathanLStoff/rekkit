use crate::structures::{block, Block, Part, Plan};
use crate::trees::Dice;

const HALF: i32 = 13;
const QUEST_ITEMS: &[(u8, &str, u8)] = &[
    (0, "minecraft:bread", 1),
    (1, "minecraft:apple", 1),
    (2, "minecraft:torch", 1),
    (3, "minecraft:paper", 1),
];
const MOSSY: Block = block("minecraft:mossy_stone_bricks");
const CHISEL: Block = block("minecraft:chiseled_stone_bricks");
const ARCH_XS: [i32; 3] = [3, 11, 19];
const CHISEL_POINTS: [(i32, i32, i32); 14] = [
    (0, 0, 0),
    (0, 1, 0),
    (0, 2, 0),
    (0, 3, 0),
    (1, 3, 0),
    (2, 3, 0),
    (8, 3, 0),
    (9, 3, 0),
    (10, 3, 0),
    (16, 3, 0),
    (17, 3, 0),
    (18, 3, 0),
    (24, 3, 0),
    (25, 3, 0),
];

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    for dir in 0..4 {
        wall(out, dir);
    }
    floor(dice, out);
    out.set([0, 5, 6], block("minecraft:blue_wool"));
    out.parts.push((
        [0, 6, 7],
        Part::Container {
            block: Block {
                id: "minecraft:dispenser",
                props: &[("facing", "north")],
            },
            items: QUEST_ITEMS,
        },
    ));
    out.mob([0, 0, 0], "quest_ram");
}

fn put(out: &mut Plan, dir: i32, lx: i32, ly: i32, lz: i32, b: Block) {
    let (dx, dz) = (lx - HALF, lz - HALF);
    let (x, z) = match dir {
        0 => (dx, dz),
        1 => (-dz, dx),
        2 => (-dx, -dz),
        _ => (dz, -dx),
    };
    out.set([x, ly, z], b);
}

fn wall(out: &mut Plan, dir: i32) {
    for ax in ARCH_XS {
        for lx in ax..=ax + 4 {
            for ly in -1..=4 {
                if lx == ax || lx == ax + 4 || ly == 4 {
                    put(out, dir, lx, ly, 0, MOSSY);
                }
            }
        }
    }
    for (x, y, z) in CHISEL_POINTS {
        put(out, dir, x, y, z, CHISEL);
    }
    for ly in 0..=4 {
        put(out, dir, 6, ly, 6, CHISEL);
    }
    for (x, y) in [(7, 4), (8, 4), (18, 4), (19, 4)] {
        put(out, dir, x, y, 6, CHISEL);
    }
    for lx in 9..=17 {
        for ly in -2..=6 {
            for lz in 5..=6 {
                let across = [0, 1, 7, 8];
                if across.contains(&(lx - 9)) || across.contains(&(ly + 2)) {
                    put(out, dir, lx, ly, lz, MOSSY);
                }
            }
        }
    }
}

fn floor(dice: &mut dyn Dice, out: &mut Plan) {
    for x in -3i32..=3 {
        for z in -3i32..=3 {
            let keep = match x.abs().max(z.abs()) {
                3 => dice.below(2) == 0,
                2 => dice.below(3) != 0,
                _ => true,
            };
            if keep {
                out.set([x, -1, z], MOSSY);
            }
        }
    }
}
