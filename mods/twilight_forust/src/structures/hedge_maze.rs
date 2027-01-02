use crate::structures::maze::{Maze, EVEN_BIAS, ODD_BIAS};
use crate::structures::{block, Plan, Pos};
use crate::trees::Dice;

const WIDTH: i32 = 8;
const DEPTH: i32 = 8;
const TALL: i32 = 3;
const SHIFT_X: i32 = WIDTH * (EVEN_BIAS + ODD_BIAS) / 2;
const SHIFT_Z: i32 = DEPTH * (EVEN_BIAS + ODD_BIAS) / 2;

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    let maze = Maze::carve(dice, WIDTH, DEPTH);
    let mut laid = Plan::default();
    maze.render(
        dice,
        &mut laid,
        block("hedge"),
        block("minecraft:torch"),
        TALL,
    );
    laid.chest(
        maze.cell_center(WIDTH - 1, DEPTH - 1),
        "chests/hedge_maze",
        "north",
    );
    for (pos, part) in laid.parts {
        let shifted: Pos = [pos[0] - SHIFT_X, pos[1], pos[2] - SHIFT_Z];
        out.parts.push((shifted, part));
    }
}
