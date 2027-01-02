use crate::trees::{Cell, Dice, Pos, View};

pub fn plan(view: &dyn View, dice: &mut dyn Dice, floor: i32) -> Vec<(Pos, &'static str)> {
    let mut blocks: Vec<(Pos, &'static str)> = Vec::new();
    let mut x = 0;
    let mut z = 0;
    let mut y = 0;
    while y > floor {
        let above = [x, y + 1, z];
        let supported = matches!(view.cell(above), Cell::Log | Cell::Leaves)
            || blocks.last().is_some_and(|(at, _)| *at == above);
        if matches!(view.cell([x, y, z]), Cell::Air | Cell::Plant) && supported && dice.below(6) > 0
        {
            blocks.push(([x, y, z], "twilight_forust:root_strands"));
        } else {
            x = dice.below(4) as i32 - dice.below(4) as i32;
            z = dice.below(4) as i32 - dice.below(4) as i32;
        }
        y -= 1;
    }
    blocks
}
