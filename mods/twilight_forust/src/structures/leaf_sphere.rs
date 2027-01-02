use crate::structures::{block, Block, Plan, Pos};
use crate::trees::{roll, Dice};

const LEAVES: Block = block("twilight_forust:twilight_oak_leaves");

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    let radius = 2 + roll(dice, 3);
    sphere(out, [0, radius, 0], radius);
}

pub fn sphere(out: &mut Plan, centre: Pos, radius: i32) {
    for dx in 0..=radius {
        for dy in 0..=radius {
            for dz in 0..=radius {
                let mut axes = [dx, dy, dz];
                axes.sort_unstable();
                let dist = (f64::from(axes[2])
                    + 0.5 * f64::from(axes[1])
                    + 0.25 * f64::from(axes[0])) as i32;
                if dist > radius {
                    continue;
                }
                for x in mirrors(dx) {
                    for y in mirrors(dy) {
                        for z in mirrors(dz) {
                            out.fill([centre[0] + x, centre[1] + y, centre[2] + z], LEAVES);
                        }
                    }
                }
            }
        }
    }
}

fn mirrors(d: i32) -> Vec<i32> {
    if d == 0 {
        vec![0]
    } else {
        vec![d, -d]
    }
}
