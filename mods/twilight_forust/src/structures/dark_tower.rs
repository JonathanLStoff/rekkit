use crate::structures::{block, dark_tower_rooms, lich_tower, Block, Part, Plan, Pos, SeedDice};
use crate::trees::Dice;

const FLOOR: i32 = 5;
const BRIDGE_Y: i32 = 10;
const MAIN_TOP: i32 = 35;
const BOSS_Y: i32 = MAIN_TOP - FLOOR + 1;
const BOSS_ROW: i32 = 12;
const BOSS_SPAWN: Pos = [9, BOSS_Y, 15];
const WING_HEIGHTS: [i32; 2] = [15, 20];
const VANISHING: Block = block("vanishing_block");
const REAPPEARING: Block = block("reappearing_block");
const LOCKED: Block = Block {
    id: "locked_vanishing_block",
    props: &[("locked", "true")],
};

pub const PIECES: [(Pos, Pos); 10] = [
    ([0, 0, 0], [18, 35, 18]),
    ([-13, 0, 5], [-5, 20, 13]),
    ([23, 0, 5], [31, 20, 13]),
    ([5, 0, -13], [13, 20, -5]),
    ([5, 0, 26], [13, 20, 34]),
    ([-4, 10, 8], [-1, 13, 10]),
    ([19, 10, 8], [22, 13, 10]),
    ([8, 10, -4], [10, 13, -1]),
    ([8, 10, 19], [10, 13, 25]),
    ([7, 0, 19], [11, 4, 21]),
];

struct Tower {
    x0: i32,
    z0: i32,
    size: i32,
    height: i32,
}

impl Tower {
    fn edge(&self) -> (i32, i32) {
        (self.x0 + self.size - 1, self.z0 + self.size - 1)
    }

    fn key_chest(&self) -> Pos {
        [self.x0 + 2, BRIDGE_Y + 1, self.z0 + 6]
    }
}

fn wood() -> Block {
    block("towerwood_planks")
}

fn air() -> Block {
    block("minecraft:air")
}

fn shell(out: &mut Plan, t: &Tower, rooms_on_ground: bool, boss: bool) {
    let (x1, z1) = t.edge();
    let cx = t.x0 + t.size / 2;
    let cz = t.z0 + t.size / 2;
    let mut walls = SeedDice::new(
        ((t.x0 as u64) << 32) ^ (t.z0 as u32 as u64) ^ ((t.size as u64) << 16) ^ (t.height as u64),
    );
    for y in 0..=t.height {
        for x in t.x0..=x1 {
            for z in t.z0..=z1 {
                let edge = x == t.x0 || x == x1 || z == t.z0 || z == z1;
                let b = if y % FLOOR == 0 {
                    wood()
                } else if edge {
                    lich_tower::wood(&mut walls)
                } else {
                    air()
                };
                out.set([x, y, z], b);
            }
        }
    }
    for y in 1..t.height {
        if y % FLOOR == 0 || (y < FLOOR && !rooms_on_ground) {
            continue;
        }
        if boss && y >= BOSS_Y {
            continue;
        }
        for z in t.z0 + 1..z1 {
            let open = (cz - 1..=cz + 1).contains(&z);
            out.set([cx, y, z], if open { air() } else { wood() });
        }
    }
    if boss {
        for y in BOSS_Y..t.height {
            for x in t.x0 + 1..x1 {
                out.set([x, y, BOSS_ROW], wood());
            }
            for x in 8..=10 {
                if y < BOSS_Y + 3 {
                    out.set([x, y, BOSS_ROW], LOCKED);
                }
            }
        }
        out.spawner(BOSS_SPAWN, "tower_boss");
    }
    for y in 1..t.height {
        out.set([t.x0 + 1, y, t.z0 + 1], block("minecraft:ladder"));
    }
}

fn bridge(out: &mut Plan, from: [i32; 2], to: [i32; 2]) {
    out.cuboid(
        [from[0], BRIDGE_Y, from[1]],
        [to[0], BRIDGE_Y, to[1]],
        Part::Set(wood()),
    );
    out.cuboid(
        [from[0], BRIDGE_Y + 1, from[1]],
        [to[0], BRIDGE_Y + 3, to[1]],
        Part::Set(air()),
    );
}

fn hall(out: &mut Plan) {
    out.cuboid([7, 0, 19], [11, 4, 21], Part::Set(air()));
    out.cuboid([7, 0, 19], [11, 0, 21], Part::Set(wood()));
    out.cuboid([7, 4, 19], [11, 4, 21], Part::Set(wood()));
    out.cuboid([7, 1, 19], [7, 3, 21], Part::Set(wood()));
    out.cuboid([11, 1, 19], [11, 3, 21], Part::Set(wood()));
    out.cuboid([7, 1, 21], [11, 3, 21], Part::Set(wood()));
    out.cuboid([8, 1, 21], [10, 3, 21], Part::Set(air()));
}

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    let wing_h = WING_HEIGHTS[dice.below(2) as usize];
    let main = Tower {
        x0: 0,
        z0: 0,
        size: 19,
        height: MAIN_TOP,
    };
    let wings = [
        Tower {
            x0: -13,
            z0: 5,
            size: 9,
            height: wing_h,
        },
        Tower {
            x0: 23,
            z0: 5,
            size: 9,
            height: wing_h,
        },
        Tower {
            x0: 5,
            z0: -13,
            size: 9,
            height: wing_h,
        },
        Tower {
            x0: 5,
            z0: 26,
            size: 9,
            height: wing_h,
        },
    ];
    shell(out, &main, false, true);
    dark_tower_rooms::furnish(dice, out, 0, 0, 19, BOSS_Y, &[(4, 4), (16, 16)]);
    dark_tower_rooms::beard(out, 0, 0, 19);
    dark_tower_rooms::roof(out, 0, 0, 19, MAIN_TOP);
    out.chest([16, 6, 16], "chests/dark_tower_cache", "north");
    out.chest([14, BOSS_Y, 15], "chests/dark_tower_boss", "north");
    for y in [6, 11, 16, 21, 26] {
        out.spawner([4, y, 4], "mini_ghast");
    }
    for wing in &wings {
        shell(out, wing, true, false);
        out.chest(wing.key_chest(), "chests/dark_tower_key", "north");
    }
    bridge(out, [-4, 8], [-1, 10]);
    bridge(out, [19, 8], [22, 10]);
    bridge(out, [8, -4], [10, -1]);
    bridge(out, [8, 19], [10, 25]);
    hall(out);
    let vanish = Part::Set(VANISHING);
    let reappear = Part::Set(REAPPEARING);
    let openings: [([i32; 3], [i32; 3], Part); 10] = [
        ([0, 11, 8], [0, 13, 10], vanish),
        ([18, 11, 8], [18, 13, 10], vanish),
        ([8, 11, 0], [10, 13, 0], vanish),
        ([8, 11, 18], [10, 13, 18], vanish),
        ([8, 1, 18], [10, 3, 18], reappear),
        ([-5, 11, 8], [-5, 13, 10], vanish),
        ([23, 11, 8], [23, 13, 10], vanish),
        ([8, 11, -5], [10, 13, -5], vanish),
        ([8, 11, 26], [10, 13, 26], vanish),
        ([8, 1, 21], [10, 3, 21], Part::Set(air())),
    ];
    for (from, to, part) in openings {
        out.cuboid(from, to, part);
    }
}
