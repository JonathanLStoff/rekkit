use crate::trees::{Cell, Dice, Pos, View};

pub fn plan(view: &dyn View, dice: &mut dyn Dice, floor: i32) -> Option<Vec<(Pos, &'static str)>> {
    let mut x = 0;
    let mut z = 0;
    let mut y = 0;
    while y > floor {
        if matches!(view.cell([x, y, z]), Cell::Air | Cell::Plant)
            && matches!(view.cell([x, y + 1, z]), Cell::Log | Cell::Leaves)
            && dice.below(6) > 0
        {
            return Some(vec![([x, y, z], "twilight_forust:root_strands")]);
        }
        x = dice.below(4) as i32 - dice.below(4) as i32;
        z = dice.below(4) as i32 - dice.below(4) as i32;
        y -= 1;
    }
    None
}
