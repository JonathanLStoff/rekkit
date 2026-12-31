use super::leaf_sphere::sphere;
use crate::structures::{block, Block, Plan, Pos};
use crate::trees::{add, lerp, line, offset, roll, Dice};

const LOG: Block = block("twilight_forust:twilight_oak_log");
const LADDER: Block = Block {
    id: "minecraft:ladder",
    props: &[("facing", "west")],
};
const AIR: Block = block("minecraft:air");
const CHEST_TABLE: &str = "chests/hill_1";
const ROOT_DEPTH: i32 = 6;

struct Ring {
    y: i32,
    tilt: f64,
    length: f64,
    min: i32,
    max: i32,
    size: u8,
}

pub fn plan(dice: &mut dyn Dice, out: &mut Plan) {
    let height = 32 + roll(dice, 64);
    let radius = 1 + roll(dice, 4);
    let hollow = radius / 2;
    let base = [radius, 0, radius];
    trunk(out, height, radius, hollow);
    sphere(out, [radius, height, radius], 3);
    for _ in 0..3 + roll(dice, 3) {
        let y = (f64::from(height) * dice.unit() * 0.9) as i32 + height / 10;
        let angle = dice.unit();
        let start = add([base[0], y, base[2]], offset(f64::from(radius), angle, 0.5));
        branch(out, dice, start, 4.0, angle, 0.35, 1);
    }
    let crown = radius * 4 + 4;
    let bvar = radius + 2;
    let rings = [
        Ring {
            y: height - crown,
            tilt: 0.35,
            length: f64::from(crown),
            min: bvar + 2,
            max: bvar + 4,
            size: 2,
        },
        Ring {
            y: height - crown / 2,
            tilt: 0.28,
            length: f64::from(crown),
            min: bvar + 2,
            max: bvar + 4,
            size: 1,
        },
        Ring {
            y: height,
            tilt: 0.15,
            length: f64::from(crown),
            min: 2,
            max: 5,
            size: 2,
        },
        Ring {
            y: height,
            tilt: 0.05,
            length: f64::from(crown / 2),
            min: bvar,
            max: bvar + 2,
            size: 1,
        },
    ];
    for ring in rings {
        ring_branches(out, dice, base, radius, ring);
    }
    if hollow >= 1 {
        for y in 1..height {
            out.set([radius + hollow, y, radius], LADDER);
        }
        out.set([radius + hollow + 1, 0, radius], AIR);
        out.set([radius + hollow + 1, 1, radius], AIR);
        out.chest([radius, 0, radius], CHEST_TABLE, "east");
    }
}

fn trunk(out: &mut Plan, height: i32, radius: i32, hollow: i32) {
    for y in -ROOT_DEPTH..height {
        for dx in 0..=2 * radius {
            for dz in 0..=2 * radius {
                let (a, b) = ((dx - radius).abs(), (dz - radius).abs());
                let dist = a.max(b) + (f64::from(a.min(b)) * 0.5) as i32;
                if hollow < dist && dist <= radius {
                    if y < 1 {
                        out.fill([dx, y, dz], LOG);
                    } else {
                        out.set([dx, y, dz], LOG);
                    }
                }
            }
        }
    }
}

fn ring_branches(out: &mut Plan, dice: &mut dyn Dice, base: Pos, radius: i32, ring: Ring) {
    let count = ring.min + roll(dice, ring.max - ring.min + 1);
    let turn = dice.unit();
    for i in 0..=count {
        let angle = f64::from(i) / f64::from(count) + turn;
        let start = add(
            [base[0], ring.y, base[2]],
            offset(f64::from(radius), angle, 0.5),
        );
        branch(out, dice, start, ring.length, angle, ring.tilt, ring.size);
    }
}

fn draw(out: &mut Plan, a: Pos, b: Pos) {
    for p in line(a, b) {
        out.set(p, LOG);
    }
}

fn branch(
    out: &mut Plan,
    dice: &mut dyn Dice,
    start: Pos,
    length: f64,
    angle: f64,
    tilt: f64,
    size: u8,
) {
    let end = add(start, offset(length, angle, tilt));
    draw(out, start, end);
    let cap = (length / 5.0) as i32;
    match size {
        0 => sphere(out, end, 1 + roll(dice, 2)),
        1 => {
            for _ in 0..(1 + roll(dice, 3)).min(cap) {
                let f = 0.2 + 0.6 * dice.unit();
                sphere(out, lerp(start, end, f), 2);
            }
            sphere(out, end, 2);
            let subs = (1 + roll(dice, 3)).min(cap);
            for i in 0..subs {
                let f = 0.2 + 0.8 * dice.unit();
                let turn = angle + 0.8 / f64::from(subs) * f64::from(i) - 0.4;
                let sub_tilt = tilt * (0.15 + 0.75 * dice.unit());
                branch(
                    out,
                    dice,
                    lerp(start, end, f),
                    0.4 * length,
                    turn,
                    sub_tilt,
                    0,
                );
            }
        }
        _ => {
            let shifts = [[1, 0, 0], [0, 0, 1], [1, 0, 1]];
            for shift in shifts.iter().take(roll(dice, 3) as usize) {
                draw(out, add(start, *shift), add(end, *shift));
            }
            sphere(out, end, 3);
            let mediums = roll(dice, (length / 6.0) as i32) + roll(dice, 2) + 1;
            for i in 0..mediums {
                let f = 0.3 + 0.3 * dice.unit();
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let turn = angle + side * 0.225 * dice.unit();
                branch(out, dice, lerp(start, end, f), 0.6 * length, turn, tilt, 1);
            }
            for i in 0..(1 + roll(dice, 2)) {
                let f = 0.25 + 0.25 * dice.unit();
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let turn = angle + side * 0.25 * dice.unit();
                branch(
                    out,
                    dice,
                    lerp(start, end, f),
                    (0.3 * length).max(2.0),
                    turn,
                    tilt,
                    0,
                );
            }
        }
    }
}
