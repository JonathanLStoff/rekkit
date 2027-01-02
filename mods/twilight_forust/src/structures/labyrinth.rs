use crate::structures::labyrinth_rooms::{self as rooms, covered, interior, Kind, OX, OZ};
use crate::structures::maze::Maze;
use crate::structures::{block, Block, Part, Plan};
use crate::trees::{roll, Dice};

const CELLS: i32 = 22;
const PITCH: i32 = 5;
const SPAN: i32 = CELLS * PITCH;
const ENTRANCE: (i32, i32) = (11, 11);
const UPPER_BASE: i32 = -14;
const LOWER_BASE: i32 = -24;
const UPPER_KINDS: [Kind; 7] = [
    Kind::Plain,
    Kind::Exit,
    Kind::Collapse,
    Kind::Collapse,
    Kind::Fountain,
    Kind::Spawner,
    Kind::Spawner,
];
const LOWER_KINDS: [Kind; 7] = [
    Kind::Plain,
    Kind::Boss,
    Kind::Mushroom,
    Kind::Mushroom,
    Kind::Vault,
    Kind::Spawner,
    Kind::Spawner,
];

const AIR: Block = block("minecraft:air");
const STONE: Block = block("mazestone");
const ALT_STONE: Block = block("mazestone_border");
const FLOOR: Block = block("mazestone_mosaic");
const ROOF: Block = block("mazestone_brick");
const BEDROCK: Block = block("minecraft:bedrock");
const ALT_ROLL: f64 = 0.2;

struct Level {
    base: i32,
    deep: bool,
    maze: Maze,
    rooms: Vec<((i32, i32), Kind)>,
}

fn place_rooms(
    dice: &mut dyn Dice,
    start: (i32, i32),
    kinds: &[Kind; 7],
) -> Vec<((i32, i32), Kind)> {
    let mut placed = vec![(start, kinds[0])];
    for (i, &kind) in kinds.iter().enumerate().skip(1) {
        let range = if i == 1 { 7 } else { 4 };
        for _ in 0..400 {
            let cell = (1 + roll(dice, CELLS - 2), 1 + roll(dice, CELLS - 2));
            if placed
                .iter()
                .all(|&((x, z), _)| (x - cell.0).abs().max((z - cell.1).abs()) >= range)
            {
                placed.push((cell, kind));
                break;
            }
        }
    }
    placed
}

fn wall(maze: &Maze, bx: i32, bz: i32) -> bool {
    let (cx, ox) = (bx / PITCH, bx % PITCH);
    let (cz, oz) = (bz / PITCH, bz % PITCH);
    match (ox == 0, oz == 0) {
        (true, true) => true,
        (true, false) => cx == 0 || cx == CELLS || !maze.open(cx - 1, cz, 1),
        (false, true) => cz == 0 || cz == CELLS || !maze.open(cx, cz - 1, 2),
        (false, false) => false,
    }
}

fn render(dice: &mut dyn Dice, plan: &mut Plan, level: &Level) {
    let base = level.base;
    if level.deep {
        plan.cuboid(
            [OX, base - 1, OZ],
            [OX + SPAN, base + 5, OZ + SPAN],
            Part::Set(BEDROCK),
        );
    } else {
        plan.cuboid(
            [OX, base, OZ],
            [OX + SPAN, base, OZ + SPAN],
            Part::Set(FLOOR),
        );
        plan.cuboid(
            [OX, base + 5, OZ],
            [OX + SPAN, base + 5, OZ + SPAN],
            Part::Set(ROOF),
        );
    }
    for bx in 0..=SPAN {
        for bz in 0..=SPAN {
            let solid = wall(&level.maze, bx, bz);
            for dy in 1..=4 {
                let b = if !solid {
                    AIR
                } else if dice.unit() < ALT_ROLL {
                    ALT_STONE
                } else {
                    STONE
                };
                plan.set([OX + bx, base + dy, OZ + bz], b);
            }
        }
    }
    for &(cell, kind) in &level.rooms {
        rooms::decorate_room(dice, plan, kind, cell, base);
    }
    for cz in 0..CELLS {
        for cx in 0..CELLS {
            if covered((cx, cz), &level.rooms) {
                continue;
            }
            let open: Vec<usize> = (0..4).filter(|&d| level.maze.open(cx, cz, d)).collect();
            match open.as_slice() {
                [d] => rooms::decorate_dead_end(dice, plan, (cx, cz), *d, base, level.deep),
                [a, b] if (a + 2) % 4 == *b => {
                    rooms::decorate_corridor(dice, plan, (cx, cz), base, level.deep)
                }
                _ => {}
            }
        }
    }
}

fn link(plan: &mut Plan, exit: (i32, i32)) {
    for x in 0..=3 {
        for z in 0..=3 {
            for y in LOWER_BASE + 5..=UPPER_BASE {
                plan.set(interior(exit.0, exit.1, x, z, y), AIR);
            }
        }
    }
}

fn surface(plan: &mut Plan) {
    let stone = block("mazestone");
    plan.cuboid([0, 0, 0], [15, 0, 15], Part::Set(stone));
    plan.hollow_cuboid([0, 1, 0], [15, 4, 15], Part::Set(stone));
    plan.cuboid([1, 1, 1], [14, 3, 14], Part::Set(AIR));
    plan.cuboid([6, 0, 6], [9, 0, 9], Part::Set(AIR));
    for y in 1..=3 {
        for c in 7..=8 {
            plan.set([c, y, 0], AIR);
            plan.set([c, y, 15], AIR);
            plan.set([0, y, c], AIR);
            plan.set([15, y, c], AIR);
        }
    }
    plan.hollow_cuboid([5, -10, 5], [10, -1, 10], Part::Set(stone));
    plan.cuboid([6, -10, 6], [9, -1, 9], Part::Set(AIR));
}

pub fn plan(dice: &mut dyn Dice, plan: &mut Plan) {
    let upper_rooms = place_rooms(dice, ENTRANCE, &UPPER_KINDS);
    let exit = upper_rooms
        .iter()
        .find(|r| r.1 == Kind::Exit)
        .map_or(ENTRANCE, |r| r.0);
    let lower_rooms = place_rooms(dice, exit, &LOWER_KINDS);
    let lower = Level {
        base: LOWER_BASE,
        deep: true,
        maze: Maze::carve(dice, CELLS, CELLS),
        rooms: lower_rooms,
    };
    let upper = Level {
        base: UPPER_BASE,
        deep: false,
        maze: Maze::carve(dice, CELLS, CELLS),
        rooms: upper_rooms,
    };
    render(dice, plan, &lower);
    render(dice, plan, &upper);
    link(plan, exit);
    surface(plan);
}
