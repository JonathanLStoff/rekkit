use crate::structures::{block, hollow_hill, Block, Part, Plan, Pos};
use crate::trees::Dice;

const LIFT: i32 = 2;
const RADIUS: i32 = 34;
const ORES: usize = 64;
const STONE_UP: usize = 64;
const STONE_DOWN: usize = 8;
const BOSS: Pos = [27, 3, 27];
const ORE: Block = block("minecraft:iron_ore");
const STONE: Block = block("minecraft:stone");

fn spot(dice: &mut dyn Dice) -> (i32, i32) {
    let span = (2 * RADIUS + 1) as u32;
    (
        dice.below(span) as i32 - RADIUS,
        dice.below(span) as i32 - RADIUS,
    )
}

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    let mut hill = Plan::default();
    hollow_hill::plan(dice, &mut hill, 2);
    for (pos, part) in hill.parts {
        if matches!(
            part,
            Part::Chest { .. } | Part::Spawner { .. } | Part::Mob { .. }
        ) {
            continue;
        }
        out.parts.push(([pos[0], pos[1] + LIFT, pos[2]], part));
    }
    for _ in 0..ORES {
        let (x, z) = spot(dice);
        out.set([x, 0, z], ORE);
    }
    for _ in 0..STONE_UP {
        let (x, z) = spot(dice);
        out.set([x, 1, z], STONE);
    }
    for _ in 0..STONE_DOWN {
        let (x, z) = spot(dice);
        out.set([x, -1, z], STONE);
    }
    out.parts.push((BOSS, Part::Spawner { mob: "hydra" }));
}
