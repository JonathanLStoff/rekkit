use crate::trees::{add, line, offset, Cell, Dice, Pos, View};

pub type Props = Vec<(&'static str, &'static str)>;

fn flag(on: bool) -> &'static str {
    if on {
        "true"
    } else {
        "false"
    }
}

fn faces(north: bool, south: bool, east: bool, west: bool, up: bool) -> Props {
    vec![
        ("north", flag(north)),
        ("south", flag(south)),
        ("east", flag(east)),
        ("west", flag(west)),
        ("up", flag(up)),
        ("down", "false"),
    ]
}

fn cap(out: &mut Vec<(Pos, &'static str, Props)>, centre: Pos, block: &'static str) {
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            let (ax, az) = (dx.abs(), dz.abs());
            let dist = if (ax, az) == (3, 3) {
                6
            } else {
                (2 * ax.max(az) + ax.min(az)) / 2
            };
            if dist > 4 {
                continue;
            }
            let props = if dist == 4 {
                faces(dz < 0, dz > 0, dx > 0, dx < 0, true)
            } else {
                faces(false, false, false, false, true)
            };
            out.push(([centre[0] + dx, centre[1], centre[2] + dz], block, props));
        }
    }
}

pub fn plan(view: &dyn View, dice: &mut dyn Dice) -> Option<Vec<(Pos, &'static str, Props)>> {
    if !matches!(view.cell([0, -1, 0]), Cell::Soil) {
        return None;
    }
    let mut height = 12;
    if dice.below(3) == 0 {
        height += dice.below(4) as i32;
    }
    if dice.below(8) == 0 {
        height += dice.below(4) as i32;
    }
    let block = if dice.below(3) == 0 {
        "minecraft:red_mushroom_block"
    } else {
        "minecraft:brown_mushroom_block"
    };
    let stem = faces(false, false, false, false, false);
    let mut out = Vec::new();
    for y in 0..height {
        out.push(([0, y, 0], block, stem.clone()));
    }
    cap(&mut out, [0, height, 0], block);
    let side = dice.below(4);
    let fly_height = 3 + dice.below(7) as i32;
    let fly = match side {
        0 => [1, fly_height, 0],
        1 => [-1, fly_height, 0],
        2 => [0, fly_height, 1],
        _ => [0, fly_height, -1],
    };
    if view.cell(fly) == Cell::Air {
        out.push((fly, "twilight_forust:firefly", Props::new()));
    }
    let count = 3 + dice.below(2);
    let shared = f64::from(dice.below(1000)) / 1000.0;
    for index in 0..count {
        let start_y = height - 5 + index as i32;
        let angle = 0.3 * f64::from(index) + shared;
        let dest = add([0, start_y, 0], offset(9.0, angle, 0.2));
        for p in line([0, start_y, 0], [dest[0], start_y, dest[2]]) {
            out.push((p, block, faces(true, true, true, true, true)));
        }
        for p in line([dest[0], start_y + 1, dest[2]], dest) {
            out.push((p, block, stem.clone()));
        }
        cap(&mut out, dest, block);
    }
    Some(out)
}
