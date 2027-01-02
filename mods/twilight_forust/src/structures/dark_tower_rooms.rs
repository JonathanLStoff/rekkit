use crate::structures::{block, Part, Plan};
use crate::trees::Dice;

const FLOOR: i32 = 5;
const WOOD: &str = "towerwood_planks";
const ROOMS: [(&str, &str); 4] = [
    ("minecraft:bookshelf", "minecraft:brewing_stand"),
    ("minecraft:furnace", "minecraft:anvil"),
    ("minecraft:water", "minecraft:water"),
    ("minecraft:nether_wart_block", "minecraft:soul_sand"),
];

pub fn beard(out: &mut Plan, x0: i32, z0: i32, size: i32) {
    let (x1, z1) = (x0 + size - 1, z0 + size - 1);
    out.hollow_cuboid(
        [x0 - 1, -2, z0 - 1],
        [x1 + 1, -1, z1 + 1],
        Part::Set(block(WOOD)),
    );
}

pub fn roof(out: &mut Plan, x0: i32, z0: i32, size: i32, height: i32) {
    let (x1, z1) = (x0 + size - 1, z0 + size - 1);
    out.cuboid(
        [x0, height + 1, z0],
        [x1, height + 1, z1],
        Part::Set(block(WOOD)),
    );
}

pub fn furnish(
    dice: &mut dyn Dice,
    out: &mut Plan,
    x0: i32,
    z0: i32,
    size: i32,
    boss_y: i32,
    reserved: &[(i32, i32)],
) {
    let (cx, cz) = (x0 + size / 2, z0 + size / 2);
    let (lo, hi) = (x0 + 3, x0 + size - 4);
    let mut base = FLOOR;
    while base + 1 < boss_y {
        let (main, second) = ROOMS[dice.below(ROOMS.len() as u32) as usize];
        let y = base + 1;
        for x in lo..=hi {
            for z in lo..=hi {
                if x == cx || (cz - 2..=cz + 2).contains(&z) || reserved.contains(&(x, z)) {
                    continue;
                }
                if (x + 2 * z) % 4 == 0 {
                    out.set([x, y, z], block(main));
                } else if (3 * x + z) % 7 == 0 {
                    out.set([x, y, z], block(second));
                }
            }
        }
        base += FLOOR;
    }
}
