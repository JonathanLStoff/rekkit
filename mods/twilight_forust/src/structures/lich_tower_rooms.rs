use crate::structures::lich_tower::{
    wall_cell, Wing, BIRCH_TRIM, BRICKS, BRICK_SLAB, DIRS, FENCE, GLASS, GRASS, IRON_BARS, LADDERS,
    LAVA, OAK_PLANKS, OAK_STAIRS, PLANKS, SOUL_SAND, STONE_DOUBLE, STONE_SLAB, TORCH, VINES, WATER,
};
use crate::structures::{block, Block, Plan};
use crate::trees::{roll, Dice};

const COBWEB: Block = block("minecraft:cobweb");
const BOOKSHELF: Block = block("minecraft:bookshelf");
const STONE: Block = block("minecraft:stone");
const SAND: Block = block("minecraft:sand");
const CACTUS: Block = block("minecraft:cactus");
const DEAD_BUSH: Block = block("minecraft:dead_bush");
const BROWN_MUSHROOM: Block = block("minecraft:brown_mushroom");
const PRESSURE_PLATE: Block = block("minecraft:oak_pressure_plate");
const MOSSY_COBBLE: Block = block("minecraft:mossy_cobblestone");

pub fn decorate(dice: &mut dyn Dice, out: &mut Plan, w: &mut Wing) {
    let opened = w.open.iter().filter(|o| **o).count();
    if w.size > 3 && opened == 1 {
        dead_end(dice, out, w);
    } else {
        stair_tower(dice, out, w);
    }
}

fn ladder_cell(d: usize, s: i32) -> (i32, i32) {
    match d {
        0 => (s - 2, s / 2 - 1),
        1 => (s / 2 + 1, s - 2),
        2 => (1, s / 2 + 1),
        _ => (s / 2 - 1, 1),
    }
}

fn floor_slab(out: &mut Plan, w: &mut Wing, y: i32) {
    w.floors.push(y);
    for x in 1..(w.size - 1) {
        for z in 1..(w.size - 1) {
            w.at(out, x, y, z, PLANKS);
        }
    }
}

fn ladder(out: &mut Plan, w: &mut Wing, d: usize, from: i32, to: i32) {
    let (lx, lz) = ladder_cell(d, w.size);
    for y in from..=to {
        w.at(out, lx, y, lz, LADDERS[d]);
    }
    w.ladders.push((lx, lz));
}

fn dead_end(dice: &mut dyn Dice, out: &mut Plan, w: &mut Wing) {
    let h = w.height;
    let floors = (h - 1) / 5;
    if floors < 1 {
        return;
    }
    if floors == 1 {
        room(dice, out, w, 1, h, false);
        return;
    }
    let fh = h / floors;
    for k in 1..floors {
        floor_slab(out, w, k * fh);
    }
    for k in 0..floors {
        let (lo, hi) = (k * fh, (k + 1) * fh);
        if k + 1 < floors {
            ladder(out, w, ((3 + k) % 4) as usize, lo + 1, hi + 1);
        }
        room(dice, out, w, lo + 1, hi, k > 0);
    }
}

fn stair_tower(dice: &mut dyn Dice, out: &mut Plan, w: &mut Wing) {
    let h = w.height;
    let top = if h - w.highest > 8 {
        let base = w.highest + 3;
        let floors = (h - base) / 5;
        if floors >= 1 {
            let fh = (h - base) / floors;
            for k in 0..floors {
                floor_slab(out, w, base + k * fh);
            }
            ladder(out, w, 3, base - 2, base + 1);
            for k in 0..(floors - 1) {
                ladder(
                    out,
                    w,
                    ((3 + k) % 4) as usize,
                    base + k * fh + 1,
                    base + (k + 1) * fh + 1,
                );
            }
        }
        base + 1
    } else {
        h
    };
    top_decor(dice, out, w, top);
    stair_floor(dice, out, w);
}

fn room(dice: &mut dyn Dice, out: &mut Plan, w: &mut Wing, bottom: i32, top: i32, down: bool) {
    if !down && roll(dice, 7) == 0 {
        well(dice, out, w, bottom, 5);
    } else if !down && roll(dice, 7) == 0 {
        skeleton(dice, out, w, bottom, top);
    } else if !down && roll(dice, 6) == 0 {
        zombie(dice, out, w, bottom);
    } else if !down && roll(dice, 5) == 0 {
        cactus(dice, out, w, bottom, top);
    } else if down && roll(dice, 4) == 0 {
        treasure(out, w, bottom, top);
    } else if roll(dice, 5) == 0 {
        webs(dice, out, w, bottom, top);
    } else if down && roll(dice, 12) == 0 {
        rock(dice, out, w, bottom, top);
    } else if roll(dice, 3) == 0 {
        full_library(dice, out, w, bottom, top);
    } else {
        library(dice, out, w, bottom, top);
    }
}

fn well(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, y: i32, ring_min: i32) {
    let c = w.size / 2;
    let liquid = if roll(dice, 4) == 0 { LAVA } else { WATER };
    w.at(out, c, y, c, liquid);
    w.at(out, c, y - 1, c, WATER);
    if w.size > ring_min {
        for dx in -1..=1 {
            for dz in -1..=1 {
                if (dx, dz) != (0, 0) {
                    w.at(out, c + dx, y, c + dz, BRICKS);
                }
            }
        }
        for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            w.at(out, c + dx, y + 1, c + dz, BRICK_SLAB);
        }
    }
}

fn stair_floor(dice: &mut dyn Dice, out: &mut Plan, w: &Wing) {
    if w.size <= 5 {
        return;
    }
    if roll(dice, 3) == 0 {
        well(dice, out, w, 1, 7);
    } else if w.size >= 15 || roll(dice, 3) < 2 {
        planter(out, w);
    }
}

fn planter(out: &mut Plan, w: &Wing) {
    let c = w.size / 2;
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        w.at(out, c + dx, 1, c + dz, STONE_SLAB);
    }
    if w.size > 7 {
        for (dx, dz) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            w.at(out, c + dx, 1, c + dz, STONE_DOUBLE);
        }
    }
    w.at(out, c, 1, c, GRASS);
    w.at(out, c, 2, c, block("minecraft:potted_oak_sapling"));
}

fn top_decor(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, top: i32) {
    let pick = if w.size > 5 {
        roll(dice, 4)
    } else {
        1 + roll(dice, 3)
    };
    match pick {
        0 => chandelier(dice, out, w, top),
        1 => hanging(dice, out, w, top, Hang::Chains),
        2 => hanging(dice, out, w, top, Hang::Books),
        _ => hanging(dice, out, w, top, Hang::Vines),
    }
}

fn chandelier(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, top: i32) {
    if top < 8 || w.size < 8 {
        return;
    }
    let c = w.size / 2;
    let cy = top - roll(dice, top - 7) - 2;
    for y in cy..=(top - 2) {
        w.at(out, c, y, c, FENCE);
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)] {
        w.at(out, c + dx, cy, c + dz, FENCE);
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        w.at(out, c + dx, cy + 1, c + dz, TORCH);
    }
}

#[derive(Clone, Copy)]
enum Hang {
    Chains,
    Books,
    Vines,
}

fn hanging(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, top: i32, kind: Hang) {
    let s = w.size;
    let filled = if s < 15 { 2 } else { 4 };
    let span = s - 2 * filled;
    let mut placed: Vec<(i32, i32)> = Vec::new();
    for _ in 0..(s + 2) {
        let (x, z) = (filled + roll(dice, span), filled + roll(dice, span));
        if placed
            .iter()
            .any(|&(px, pz)| (px - x).abs() <= 1 && (pz - z).abs() <= 1)
        {
            continue;
        }
        placed.push((x, z));
        let len = 1 + roll(dice, top - 7);
        let bottom = top - 1 - len;
        match kind {
            Hang::Chains => {
                for y in bottom..=(top - 2) {
                    w.at(out, x, y, z, IRON_BARS);
                }
                ball(dice, out, w, x, bottom - 1, z);
            }
            Hang::Books => {
                let shelf_bottom = 2 + roll(dice, top - 7);
                let shelf_top = roll(dice, shelf_bottom - 1) + 2;
                for y in shelf_top..=shelf_bottom {
                    w.at(out, x, top - y, z, BOOKSHELF);
                }
            }
            Hang::Vines => {
                for y in bottom..=(top - 2) {
                    w.at(out, x, y, z, MOSSY_COBBLE);
                    for (d, &(dx, dz)) in DIRS.iter().enumerate() {
                        w.at(out, x + dx, y, z + dz, VINES[(d + 2) % 4]);
                    }
                }
            }
        }
    }
    if let Hang::Vines = kind {
        for y in (w.highest + 3)..=(top - 2) {
            for side in 0..4 {
                for t in 1..(s - 1) {
                    if roll(dice, 3) == 0 {
                        let (wx, wz) = wall_cell(side, t, s);
                        let (dx, dz) = DIRS[side];
                        w.at(out, wx - dx, y, wz - dz, VINES[side]);
                    }
                }
            }
        }
    }
}

fn ball(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, x: i32, y: i32, z: i32) {
    let b = match roll(dice, 10) {
        0 => block("minecraft:iron_block"),
        1 => BOOKSHELF,
        2 => block("minecraft:netherrack"),
        3 => SOUL_SAND,
        4 => GLASS,
        5 => block("minecraft:lapis_block"),
        6 => block("minecraft:infested_stone_bricks"),
        _ => block("minecraft:glowstone"),
    };
    w.at(out, x, y, z, b);
}

fn skeleton(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let (c, s) = (w.size / 2, w.size);
    w.spawner(out, c, bottom + 2, c, "minecraft:skeleton");
    let mut cols: Vec<(i32, i32)> = Vec::new();
    for _ in 0..(s + 2) {
        let (x, z) = (2 + roll(dice, s - 4), 2 + roll(dice, s - 4));
        if (x, z) == (c, c)
            || cols
                .iter()
                .any(|&(a, b)| (a - x).abs() <= 1 && (b - z).abs() <= 1)
        {
            continue;
        }
        cols.push((x, z));
        for y in bottom..top {
            w.at(out, x, y, z, IRON_BARS);
        }
    }
    for x in 1..(s - 1) {
        for z in 1..(s - 1) {
            let ring = x == 1 || z == 1 || x == s - 2 || z == s - 2;
            if ring && !w.blocked(x, z) {
                w.at(out, x, top - 1, z, COBWEB);
            }
        }
    }
}

fn zombie(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32) {
    let (c, s) = (w.size / 2, w.size);
    w.spawner(out, c, bottom + 2, c, "minecraft:zombie");
    for x in 1..(s - 1) {
        for z in 1..(s - 1) {
            if !w.blocked(x, z) && roll(dice, 5) == 0 {
                w.at(out, x, bottom, z, BROWN_MUSHROOM);
            }
        }
    }
    let mut cols: Vec<(i32, i32)> = Vec::new();
    for _ in 0..(s - 1) {
        let (x, z) = (2 + roll(dice, s - 4), 2 + roll(dice, s - 4));
        if w.blocked(x, z) || cols.contains(&(x, z)) {
            continue;
        }
        cols.push((x, z));
        w.at(out, x, bottom, z, IRON_BARS);
        w.at(out, x, bottom + 1, z, BIRCH_TRIM);
        w.at(out, x, bottom + 2, z, SOUL_SAND);
    }
}

fn cactus(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let (c, s) = (w.size / 2, w.size);
    for x in 1..(s - 1) {
        for z in 1..(s - 1) {
            w.at(out, x, bottom - 1, z, SAND);
            if !w.blocked(x, z) && roll(dice, 4) == 0 {
                w.at(out, x, bottom, z, DEAD_BUSH);
            }
        }
    }
    let mut cols: Vec<(i32, i32)> = Vec::new();
    for _ in 0..(s + 12) {
        let (x, z) = (1 + roll(dice, s - 2), 1 + roll(dice, s - 2));
        if (x, z) == (c, c)
            || w.blocked(x, z)
            || cols
                .iter()
                .any(|&(a, b)| (a - x).abs() <= 1 && (b - z).abs() <= 1)
        {
            continue;
        }
        cols.push((x, z));
        for y in bottom..top {
            w.at(out, x, y, z, CACTUS);
        }
    }
}

fn treasure(out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let (c, s) = (w.size / 2, w.size);
    for (dx, dz, f) in [(0, -1, 0), (-1, 0, 3), (1, 0, 1), (0, 1, 2)] {
        w.at(out, c + dx, bottom, c + dz, OAK_STAIRS[0][f]);
        w.at(out, c + dx, top - 1, c + dz, OAK_STAIRS[1][f]);
    }
    for y in [bottom, top - 1] {
        w.at(out, c, y, c, OAK_PLANKS);
        if s > 5 {
            for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                w.at(out, c + dx, y, c + dz, OAK_PLANKS);
            }
        }
    }
    if s > 5 {
        for (x, z) in [(1, 1), (s - 2, 1), (1, s - 2), (s - 2, s - 2)] {
            for y in (bottom + 1)..=(top - 2) {
                w.at(out, x, y, z, BRICKS);
            }
        }
    }
    w.chest(out, c, bottom + 1, c, "chests/tower_room");
}

fn webs(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let (c, s) = (w.size / 2, w.size);
    for y in bottom..top {
        let chance = top - y + 2;
        for x in 1..(s - 1) {
            for z in 1..(s - 1) {
                if !w.ladders.contains(&(x, z)) && roll(dice, chance) == 0 {
                    w.at(out, x, y, z, COBWEB);
                }
            }
        }
    }
    if roll(dice, 5) == 0 {
        let mob = match roll(dice, 4) {
            0 => "minecraft:spider",
            1 => "hedge_spider",
            2 => "swarm_spider",
            _ => "minecraft:cave_spider",
        };
        w.spawner(out, c, bottom + 2, c, mob);
    } else {
        furniture(dice, out, w, bottom);
    }
}

fn furniture(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32) {
    let c = w.size / 2;
    if roll(dice, 3) < 2 {
        w.at(out, c, bottom, c, FENCE);
        w.at(out, c, bottom + 1, c, PRESSURE_PLATE);
    }
    for (f, &(dx, dz)) in DIRS.iter().enumerate() {
        if roll(dice, 3) == 0 {
            w.at(out, c + dx, bottom, c + dz, OAK_STAIRS[0][(f + 2) % 4]);
        }
    }
}

fn rock(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let s = w.size;
    for y in bottom..top {
        for x in 1..(s - 1) {
            for z in 1..(s - 1) {
                if !w.ladders.contains(&(x, z)) && roll(dice, 9) != 0 {
                    w.at(out, x, y, z, STONE);
                }
            }
        }
    }
}

fn library(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let s = w.size;
    for y in bottom..=(top - 2) {
        for x in 1..(s - 1) {
            for z in 1..(s - 1) {
                let ring = x == 1 || z == 1 || x == s - 2 || z == s - 2;
                if ring && !w.blocked(x, z) {
                    w.at(out, x, y, z, BOOKSHELF);
                }
            }
        }
    }
    if s > 5 {
        if roll(dice, 2) == 0 {
            library_treasure(out, w, top);
        }
        if roll(dice, 2) == 0 {
            furniture(dice, out, w, bottom);
        }
    }
}

fn full_library(dice: &mut dyn Dice, out: &mut Plan, w: &Wing, bottom: i32, top: i32) {
    let s = w.size;
    for y in bottom..=(top - 2) {
        for x in 1..(s - 1) {
            for z in 1..(s - 1) {
                let diag = (x % 2 == 1 && (x..=(s - x - 1)).contains(&z))
                    || (z % 2 == 1 && (z..=(s - z - 1)).contains(&x));
                if diag && !w.blocked(x, z) {
                    w.at(out, x, y, z, BOOKSHELF);
                }
            }
        }
    }
    if s > 5 && roll(dice, 2) == 0 {
        library_treasure(out, w, top);
    }
}

fn library_treasure(out: &mut Plan, w: &Wing, top: i32) {
    let s = w.size;
    for (x, z) in [(2, 1), (s - 2, 2), (s - 3, s - 2), (1, s - 3)] {
        if !w.ladders.contains(&(x, z)) {
            w.chest(out, x, top - 2, z, "chests/tower_library");
            return;
        }
    }
}
