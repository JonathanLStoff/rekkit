use super::{add, lerp, offset, roll, root_walk, Cell, Dice, Piece, Plan, Pos, Tree, View};

const TRUNK: u8 = 0;
const BRANCH: u8 = 12;
const LEAVES: u8 = 0;
const CORE: u8 = 8;

#[derive(Clone, Copy)]
enum Size {
    Small,
    Medium,
    Large,
    Root,
}

#[derive(Clone, Copy)]
struct Limb {
    start: Pos,
    len: f64,
    angle: f64,
    tilt: f64,
    leafy: bool,
}

#[derive(Clone, Copy)]
struct Ring {
    spread: i32,
    height: i32,
    var: i32,
    len: f64,
    tilt: f64,
    min: i32,
    max: i32,
    size: Size,
    leafy: bool,
}

pub fn generate(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let height = 32 + roll(dice, 64);
    let d = 1 + roll(dice, 4);
    let clear = 4 * d + 8;
    for y in (height - clear)..=(height + clear) {
        for x in -clear..=clear {
            for z in -clear..=clear {
                if !matches!(view.cell([x, y, z]), Cell::Air | Cell::Leaves) {
                    return None;
                }
            }
        }
    }
    let mut plan = Plan::new(view);
    trunk(&mut plan, d, height, Piece::Core(CORE));
    let bvar = d + 2;
    let r = 4 * d + 4;
    let crown = [
        Ring {
            spread: d,
            height: height - r,
            var: 0,
            len: f64::from(r),
            tilt: 0.35,
            min: bvar,
            max: bvar + 2,
            size: Size::Large,
            leafy: true,
        },
        Ring {
            spread: d,
            height: height - r / 2,
            var: 0,
            len: f64::from(r),
            tilt: 0.28,
            min: bvar,
            max: bvar + 2,
            size: Size::Medium,
            leafy: true,
        },
        Ring {
            spread: d,
            height,
            var: 0,
            len: f64::from(r),
            tilt: 0.15,
            min: 2,
            max: 4,
            size: Size::Large,
            leafy: true,
        },
        Ring {
            spread: d,
            height,
            var: 0,
            len: f64::from(r / 2),
            tilt: 0.05,
            min: bvar,
            max: bvar + 2,
            size: Size::Medium,
            leafy: true,
        },
    ];
    for ring in crown {
        ring_branches(&mut plan, dice, ring);
    }
    let small_count = 3 + roll(dice, 2);
    for _ in 0..=small_count {
        let h = (f64::from(height) * dice.unit() * 0.9) as i32 + height / 10;
        let angle = dice.unit();
        let start = add([0, h, 0], offset(f64::from(d), angle, 0.5));
        let limb = Limb {
            start,
            len: 4.0,
            angle,
            tilt: 0.35,
            leafy: true,
        };
        grow(&mut plan, dice, limb, Size::Small);
    }
    let roots = [
        Ring {
            spread: d,
            height: 3,
            var: 2,
            len: 6.0,
            tilt: 0.75,
            min: 3,
            max: 5,
            size: Size::Root,
            leafy: false,
        },
        Ring {
            spread: d,
            height: 1,
            var: 2,
            len: 8.0,
            tilt: 0.9,
            min: 3,
            max: 5,
            size: Size::Root,
            leafy: false,
        },
    ];
    for ring in roots {
        ring_branches(&mut plan, dice, ring);
    }
    Some(plan.finish())
}

pub fn time(view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if view.cell([0, -1, 0]) != Cell::Soil {
        return None;
    }
    let (height, d) = (8, 1);
    let mut plan = Plan::new(view);
    trunk(&mut plan, d, height, Piece::Log(TRUNK));
    let crown = [
        Ring {
            spread: d,
            height: 4,
            var: 0,
            len: 4.0,
            tilt: 0.35,
            min: 1,
            max: 3,
            size: Size::Medium,
            leafy: true,
        },
        Ring {
            spread: d,
            height: 6,
            var: 0,
            len: 4.0,
            tilt: 0.28,
            min: 1,
            max: 3,
            size: Size::Medium,
            leafy: true,
        },
        Ring {
            spread: d,
            height: 8,
            var: 0,
            len: 4.0,
            tilt: 0.15,
            min: 2,
            max: 4,
            size: Size::Small,
            leafy: true,
        },
        Ring {
            spread: d,
            height: 8,
            var: 0,
            len: 2.0,
            tilt: 0.05,
            min: 1,
            max: 3,
            size: Size::Small,
            leafy: true,
        },
    ];
    for ring in crown {
        ring_branches(&mut plan, dice, ring);
    }
    let roots = [
        Ring {
            spread: d,
            height: 1,
            var: 0,
            len: 12.0,
            tilt: 0.75,
            min: 3,
            max: 5,
            size: Size::Root,
            leafy: false,
        },
        Ring {
            spread: d,
            height: 1,
            var: 2,
            len: 18.0,
            tilt: 0.9,
            min: 3,
            max: 5,
            size: Size::Root,
            leafy: false,
        },
    ];
    for ring in roots {
        ring_branches(&mut plan, dice, ring);
    }
    plan.set([-1, 2, 0], Piece::Core(TRUNK));
    Some(plan.finish())
}

fn trunk(plan: &mut Plan<'_>, d: i32, height: i32, marker: Piece) {
    let hollow = d / 2;
    for dy in -4..=-1 {
        for dx in -d..=d {
            for dz in -d..=d {
                if disc_dist(dx.abs(), dz.abs()) <= d {
                    let p = [dx, dy, dz];
                    let piece = if plan.air_around(p) {
                        Piece::Log(TRUNK)
                    } else {
                        Piece::Root
                    };
                    plan.set(p, piece);
                }
            }
        }
    }
    for dy in 0..=height {
        for dx in -d..=d {
            for dz in -d..=d {
                let dist = disc_dist(dx.abs(), dz.abs());
                let p = [dx, dy, dz];
                if dist > hollow && dist <= d {
                    plan.set(p, Piece::Log(TRUNK));
                } else if dist == hollow && dx == hollow {
                    plan.set(p, marker);
                }
            }
        }
    }
}

fn disc_dist(a: i32, b: i32) -> i32 {
    (f64::from(a.max(b)) + f64::from(a.min(b)) * 0.5) as i32
}

fn ring_branches(plan: &mut Plan<'_>, dice: &mut dyn Dice, ring: Ring) {
    let count = ring.min + roll(dice, ring.max - ring.min);
    let shared = dice.unit();
    let step = 1.0 / f64::from(count + 1);
    for i in 0..=count {
        let angle = f64::from(i) * step + shared;
        let height = if ring.var > 0 {
            ring.height - ring.var + roll(dice, 2 * ring.var)
        } else {
            ring.height
        };
        let start = add([0, height, 0], offset(f64::from(ring.spread), angle, 0.5));
        let limb = Limb {
            start,
            len: ring.len,
            angle,
            tilt: ring.tilt,
            leafy: ring.leafy,
        };
        grow(plan, dice, limb, ring.size);
    }
}

fn grow(plan: &mut Plan<'_>, dice: &mut dyn Dice, limb: Limb, size: Size) {
    let end = add(limb.start, offset(limb.len, limb.angle, limb.tilt));
    match size {
        Size::Root => root_walk(plan, limb.start, end, BRANCH),
        Size::Small => {
            plan.draw(limb.start, end, Piece::Log(BRANCH));
            if limb.leafy {
                let radius = 1 + roll(dice, 2);
                plan.blob(end, radius, Piece::Leaves(LEAVES));
            }
        }
        Size::Medium => {
            plan.draw(limb.start, end, Piece::Log(BRANCH));
            if limb.leafy {
                plan.blob(end, 2, Piece::Leaves(LEAVES));
            }
            let shoots = roll(dice, 2);
            let step = 0.8 / f64::from(shoots.max(1));
            for i in 0..=shoots {
                let start = lerp(limb.start, end, 0.2 + 0.8 * dice.unit());
                let angle = limb.angle + step * f64::from(i) - 0.4;
                let tilt = limb.tilt * (0.15 + 0.75 * dice.unit());
                let shoot = Limb {
                    start,
                    len: 0.4 * limb.len,
                    angle,
                    tilt,
                    leafy: limb.leafy,
                };
                grow(plan, dice, shoot, Size::Small);
            }
        }
        Size::Large => {
            plan.draw(limb.start, end, Piece::Log(BRANCH));
            for _ in 0..roll(dice, 3) {
                let side = if roll(dice, 2) == 0 {
                    [1, 0, 0]
                } else {
                    [0, 0, 1]
                };
                let dy = if roll(dice, 2) == 0 { 1 } else { -1 };
                plan.draw(
                    add(limb.start, [side[0], dy, side[2]]),
                    end,
                    Piece::Log(BRANCH),
                );
            }
            plan.blob(add(end, [0, 1, 0]), 3, Piece::Leaves(LEAVES));
            let mediums = roll(dice, (limb.len as i32) / 6 - 1) + roll(dice, 2);
            for i in 0..=mediums {
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                let angle = limb.angle + sign * 0.225 * dice.unit();
                let start = lerp(limb.start, end, 0.3 + 0.3 * dice.unit());
                let branch = Limb {
                    start,
                    len: 0.6 * limb.len,
                    angle,
                    tilt: limb.tilt,
                    leafy: limb.leafy,
                };
                grow(plan, dice, branch, Size::Medium);
            }
            for i in 0..=roll(dice, 2) {
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                let angle = limb.angle + sign * 0.25 * dice.unit();
                let start = lerp(limb.start, end, 0.25 + 0.25 * dice.unit());
                let branch = Limb {
                    start,
                    len: (0.3 * limb.len).max(2.0),
                    angle,
                    tilt: limb.tilt,
                    leafy: limb.leafy,
                };
                grow(plan, dice, branch, Size::Small);
            }
        }
    }
}
