use crate::structures::{block, Plan, Pos};
use crate::trees::Dice;

const FLOOR_Y: i32 = -3;
const CAVE_BOTTOM: i32 = -2;
const TOP_Y: i32 = 7;
const STONE: &str = "minecraft:stone";

fn radius(level: u8) -> i32 {
    (2 * i32::from(level) + 1) * 8 - 6
}

fn inside(r: i32, x: i32, y: i32, z: i32) -> bool {
    let dy = 2 * (y - FLOOR_Y);
    x * x + z * z + dy * dy <= r * r
}

fn carve(r: i32, out: &mut Plan) {
    for x in -r..=r {
        for z in -r..=r {
            for y in FLOOR_Y..=TOP_Y {
                if inside(r, x, y, z) {
                    let b = if y == FLOOR_Y {
                        block(STONE)
                    } else {
                        block("minecraft:air")
                    };
                    out.set([x, y, z], b);
                } else if inside(r + 2, x, y, z) {
                    out.fill([x, y, z], block(STONE));
                }
            }
        }
    }
}

fn cave_xz(dice: &mut dyn Dice, r: i32) -> Option<(i32, i32)> {
    for _ in 0..64 {
        let x = dice.below((2 * r + 1) as u32) as i32 - r;
        let z = dice.below((2 * r + 1) as u32) as i32 - r;
        if inside(r, x, 0, z) {
            return Some((x, z));
        }
    }
    None
}

fn ceiling(r: i32, x: i32, z: i32) -> i32 {
    (CAVE_BOTTOM..=TOP_Y)
        .rev()
        .find(|&y| inside(r, x, y, z))
        .unwrap_or(0)
}

fn ores(level: u8) -> &'static [&'static str] {
    match level {
        1 => &["minecraft:coal_ore", "minecraft:iron_ore"],
        2 => &[
            "minecraft:iron_ore",
            "minecraft:gold_ore",
            "minecraft:redstone_ore",
        ],
        _ => &[
            "minecraft:gold_ore",
            "minecraft:diamond_ore",
            "minecraft:emerald_ore",
            "minecraft:lapis_ore",
        ],
    }
}

fn mobs(level: u8) -> &'static [(&'static str, u32)] {
    match level {
        1 => &[
            ("swarm_spider", 3),
            ("minecraft:spider", 3),
            ("minecraft:zombie", 2),
            ("minecraft:silverfish", 1),
            ("redcap", 1),
        ],
        2 => &[
            ("redcap", 3),
            ("minecraft:zombie", 3),
            ("minecraft:skeleton", 2),
            ("swarm_spider", 1),
            ("minecraft:cave_spider", 1),
        ],
        _ => &[
            ("slime_beetle", 1),
            ("fire_beetle", 1),
            ("pinch_beetle", 1),
            ("minecraft:skeleton", 3),
            ("minecraft:cave_spider", 3),
            ("minecraft:creeper", 1),
            ("wraith", 1),
        ],
    }
}

fn weighted(dice: &mut dyn Dice, table: &[(&'static str, u32)]) -> &'static str {
    let total: u32 = table.iter().map(|&(_, w)| w).sum();
    let mut roll = dice.below(total);
    for &(name, w) in table {
        if roll < w {
            return name;
        }
        roll -= w;
    }
    table[0].0
}

pub fn plan(dice: &mut dyn Dice, out: &mut Plan, level: u8) {
    let level = level.clamp(1, 3);
    let l = u32::from(level);
    let r = radius(level);
    carve(r, out);

    for _ in 0..(128u32 << (l - 1)) {
        if let Some((x, z)) = cave_xz(dice, r) {
            let n = 1 + dice.below(3) as i32;
            for k in 0..n {
                let y = CAVE_BOTTOM + k;
                if inside(r, x, y, z) {
                    out.set([x, y, z], block(STONE));
                }
            }
        }
        for stone in [false, true] {
            if let Some((x, z)) = cave_xz(dice, r) {
                let top = ceiling(r, x, z);
                let n = 1 + dice.below(3) as i32;
                let ore = ores(level)[dice.below(ores(level).len() as u32) as usize];
                let b = if stone { block(STONE) } else { block(ore) };
                for k in 0..n {
                    let y = top - k;
                    if y >= CAVE_BOTTOM {
                        out.set([x, y, z], b);
                    }
                }
            }
        }
    }

    for _ in 0..l * l {
        if let Some((x, z)) = cave_xz(dice, r) {
            let y = dice.below(4) as i32;
            if inside(r, x, y, z) {
                let mob = weighted(dice, mobs(level));
                out.spawner([x, y, z], mob);
            }
        }
    }

    let table = match level {
        1 => "chests/hill_1",
        2 => "chests/hill_2",
        _ => "chests/hill_3",
    };
    for _ in 0..l * (l + 1) {
        if let Some((x, z)) = cave_xz(dice, r) {
            let pos: Pos = [x, CAVE_BOTTOM, z];
            out.chest(pos, table, "north");
        }
    }
}
