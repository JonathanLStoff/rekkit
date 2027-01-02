use crate::structures::lich_tower::{
    Bx, Wing, BIRCH_DOUBLE, BIRCH_STAIRS, BIRCH_TRIM, FENCE, PLANKS,
};
use crate::structures::{Block, Plan};
use crate::trees::{roll, Dice};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Gable,
    SlabForward,
    AttachedSlab,
    Fence,
    PointyOverhang,
    StairsOverhang,
    Stairs,
    Slab,
}

pub fn pick(dice: &mut dyn Dice, out: &mut Plan, boxes: &mut Vec<Bx>, w: &Wing) {
    let order: &[(Kind, i32)] = if w.attached {
        &[
            (Kind::Gable, 32),
            (Kind::SlabForward, 8),
            (Kind::AttachedSlab, 32),
            (Kind::Fence, 0),
        ]
    } else {
        &[
            (Kind::PointyOverhang, 8),
            (Kind::StairsOverhang, 0),
            (Kind::Stairs, 0),
            (Kind::Slab, 53),
            (Kind::Fence, 0),
        ]
    };
    for &(kind, skip) in order {
        if skip > 0 && roll(dice, skip) == 0 {
            continue;
        }
        let bx = bounds(kind, w);
        if kind == Kind::Fence || fits(boxes, w, &bx) {
            place(out, kind, w);
            boxes.push(bx);
            return;
        }
    }
}

fn frame(kind: Kind, s: i32) -> (i32, i32, i32) {
    match kind {
        Kind::Fence => (0, s, 1),
        Kind::Slab | Kind::AttachedSlab | Kind::Stairs => (0, s, s / 2),
        Kind::SlabForward | Kind::StairsOverhang => (-1, s + 2, (s + 2) / 2),
        Kind::PointyOverhang | Kind::Gable => (-1, s + 2, s + 2),
    }
}

fn bounds(kind: Kind, w: &Wing) -> Bx {
    let (off, sz, hh) = frame(kind, w.size);
    Bx::new(w.x + off, w.y + w.height, w.z + off, sz, hh, sz)
}

fn fits(boxes: &[Bx], w: &Wing, bx: &Bx) -> bool {
    boxes
        .iter()
        .enumerate()
        .all(|(i, b)| i == w.own || i == w.parent || !b.hits(bx))
}

fn place(out: &mut Plan, kind: Kind, w: &Wing) {
    let (off, sz, hh) = frame(kind, w.size);
    let (ox, oy, oz) = (w.x + off, w.y + w.height, w.z + off);
    let mut put = |lx: i32, ly: i32, lz: i32, b: Block| out.set([ox + lx, oy + ly, oz + lz], b);
    match kind {
        Kind::Fence => {
            for lx in 0..sz {
                for lz in 0..sz {
                    if lx == 0 || lz == 0 || lx == sz - 1 || lz == sz - 1 {
                        put(lx, 0, lz, FENCE);
                    }
                }
            }
        }
        Kind::Slab | Kind::SlabForward => {
            for ly in 0..hh {
                let (lo, hi) = (2 * ly, sz - 1 - 2 * ly);
                if lo > hi {
                    break;
                }
                for lx in lo..=hi {
                    for lz in lo..=hi {
                        let ring = lx == lo || lx == hi || lz == lo || lz == hi;
                        let b = if kind == Kind::SlabForward && lz == lo {
                            BIRCH_DOUBLE
                        } else if ring {
                            BIRCH_TRIM
                        } else {
                            PLANKS
                        };
                        put(lx, ly, lz, b);
                    }
                }
            }
        }
        Kind::AttachedSlab => {
            for ly in 0..hh {
                for lx in 0..sz {
                    for lz in (2 * ly)..sz {
                        let back = lz == 2 * ly;
                        let side = lx == 0 || lx == sz - 1;
                        put(lx, ly, lz, if back || side { BIRCH_TRIM } else { PLANKS });
                    }
                }
            }
        }
        Kind::Stairs | Kind::StairsOverhang => {
            for ly in 0..hh {
                let (lo, hi) = (ly, sz - 1 - ly);
                if lo > hi {
                    break;
                }
                let half = usize::from(ly == hh - 1);
                for lx in lo..=hi {
                    for lz in lo..=hi {
                        let edge_x = lx == lo || lx == hi;
                        let edge_z = lz == lo || lz == hi;
                        let b = match (edge_x, edge_z) {
                            (true, true) => BIRCH_TRIM,
                            (true, false) => BIRCH_STAIRS[half][if lx == lo { 1 } else { 3 }],
                            (false, true) => BIRCH_STAIRS[half][if lz == lo { 2 } else { 0 }],
                            _ => PLANKS,
                        };
                        put(lx, ly, lz, b);
                    }
                }
            }
        }
        Kind::PointyOverhang | Kind::Gable => {
            let slope = if sz > 10 {
                3
            } else if sz > 6 {
                2
            } else {
                1
            };
            for ly in 0..sz {
                let inset = if ly < slope { ly } else { (ly + slope) / 2 };
                let (lo, hi) = (inset, sz - 1 - inset);
                if lo > hi {
                    break;
                }
                for lx in lo..=hi {
                    for lz in lo..=hi {
                        let ring_x = lx == lo || lx == hi;
                        let ring_z = lz == lo || lz == hi;
                        let ring = if kind == Kind::Gable {
                            ring_x
                        } else {
                            ring_x || ring_z
                        };
                        put(lx, ly, lz, if ring { BIRCH_TRIM } else { PLANKS });
                    }
                }
            }
        }
    }
}
