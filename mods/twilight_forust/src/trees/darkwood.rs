use super::{add, offset, roll, root_line, Cell, Dice, Piece, Plan, Tree, View};

const TRUNK: u8 = 3;
const BRANCH: u8 = 15;
const HEDGE: u8 = 1;

const SIDES: [[i32; 3]; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const FAR_SIDES: [[i32; 3]; 4] = [[4, 0, 0], [-4, 0, 0], [0, 0, 4], [0, 0, -4]];

pub fn generate(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    let depth = (1..=16).find(|&k| view.cell([0, -k, 0]) == Cell::Soil)?;
    let o = [0, 1 - depth, 0];
    if SIDES.iter().any(|s| view.cell(add(o, *s)) == Cell::Leaves) {
        return None;
    }
    let height = 4 + roll(dice, 3);
    let mut plan = Plan::new(view);
    plan.draw(o, add(o, [0, height, 0]), Piece::Log(TRUNK));
    let shared = dice.unit();
    for i in 0..4 {
        let start = add(o, [0, height - 4 + i / 2, 0]);
        let end = plan.branch(
            start,
            8.0,
            0.23 * f64::from(i) + shared,
            0.23,
            Piece::Log(BRANCH),
        );
        let open = view.cell(add(end, [0, -1, 0])) == Cell::Air
            || view.cell(add(end, [0, 1, 0])) == Cell::Air
            || FAR_SIDES
                .iter()
                .any(|s| view.cell(add(end, *s)) == Cell::Air);
        if open {
            let size = 3 + roll(dice, 3);
            plan.disc(add(end, [0, -1, 0]), size, Piece::Hedge(HEDGE));
            plan.disc(end, size + 1, Piece::Hedge(HEDGE));
            plan.disc(add(end, [0, 1, 0]), size, Piece::Hedge(HEDGE));
            plan.disc(add(end, [0, 2, 0]), size - 2, Piece::Hedge(HEDGE));
        }
    }
    let under = add(o, [0, -1, 0]);
    let piece = if plan.air_around(o) {
        Piece::Log(TRUNK)
    } else {
        Piece::Root
    };
    plan.set(under, piece);
    let shared_roots = dice.unit();
    let roots = 3 + roll(dice, 2);
    for i in 0..roots {
        let start = add(o, [0, -i - 2, 0]);
        let end = add(start, offset(5.0, 0.3 * f64::from(i) + shared_roots, 0.8));
        root_line(&mut plan, start, end);
    }
    Some(plan.finish())
}
