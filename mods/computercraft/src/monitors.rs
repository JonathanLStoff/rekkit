//! How monitors join to one screen and come apart (`TileEntityMonitor`). A place is (right, up) as seen from the
//! front, counted from any block of the wall.

use crate::terminal::Terminal;
use serde::{Deserialize, Serialize};

pub const MAX_WIDTH: i32 = 8;
pub const MAX_HEIGHT: i32 = 6;
/// Of a block: the case around the picture, and the empty strip in it.
pub const BORDER: f32 = 0.125;
pub const MARGIN: f32 = 0.031_25;
/// One pixel of the picture at scale 1.
pub const PIXEL: f32 = 0.015_625;

/// Where a block is in its screen, and the size of that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const ALONE: Part = Part {
    x: 0,
    y: 0,
    w: 1,
    h: 1,
};

type At = (i32, i32);

/// The monitors of one kind and facing in a plane.
pub trait Wall {
    fn part(&self, at: At) -> Option<Part>;
    fn set(&mut self, at: At, part: Part);
}

/// The bottom left of the screen the block at `at` belongs to.
pub fn origin(at: At, part: Part) -> At {
    (at.0 - part.x, at.1 - part.y)
}

/// The picture of the case a block of a screen has, 0 to 15 (`getMonitorFaceTexture`).
pub fn piece(part: Part) -> i32 {
    // Of a line of blocks: the first, one between, the last.
    let along = |at: i32, count: i32| match at {
        0 => 0,
        _ if at == count - 1 => 2,
        _ => 1,
    };
    let (x, y) = (along(part.x, part.w), along(part.y, part.h));
    match (part.w, part.h) {
        (1, 1) => 0,
        (_, 1) => 1 + x,
        (1, _) => 6 - y,
        _ => 7 + 3 * y + x,
    }
}

/// Makes one screen of a rectangle.
fn lay(wall: &mut dyn Wall, from: At, w: i32, h: i32) {
    for y in 0..h {
        for x in 0..w {
            let at = (from.0 + x, from.1 + y);
            if wall.part(at).is_some() {
                wall.set(at, Part { x, y, w, h });
            }
        }
    }
}

/// Joins the screen of the block at `at` with the ones next to it while that gives a rectangle.
pub fn expand(wall: &mut dyn Wall, at: At) {
    while let Some(own) = wall.part(at) {
        let from = origin(at, own);
        let beside = |dx: i32, dy: i32| wall.part((from.0 + dx, from.1 + dy));
        let wide = |p: &Part| p.y == 0 && p.h == own.h && p.w + own.w <= MAX_WIDTH;
        let high = |p: &Part| p.x == 0 && p.w == own.w && p.h + own.h <= MAX_HEIGHT;
        let (start, w, h) = if let Some(left) = beside(-1, 0).filter(wide) {
            ((from.0 - left.w, from.1), own.w + left.w, own.h)
        } else if let Some(right) = beside(own.w, 0).filter(wide) {
            (from, own.w + right.w, own.h)
        } else if let Some(above) = beside(0, own.h).filter(high) {
            (from, own.w, own.h + above.h)
        } else if let Some(below) = beside(0, -1).filter(high) {
            ((from.0, from.1 - below.h), own.w, own.h + below.h)
        } else {
            return;
        };
        lay(wall, start, w, h);
    }
}

/// The block that was `part` of its screen at `at` is gone (`wall` no longer has it): the rest forms new screens.
pub fn split(wall: &mut dyn Wall, at: At, part: Part) {
    let from = origin(at, part);
    let rows = [
        // The rows below, the pieces left and right of the gap, and the rows above.
        (from, part.w, part.y),
        ((from.0, at.1), part.x, 1),
        ((at.0 + 1, at.1), part.w - part.x - 1, 1),
        ((from.0, at.1 + 1), part.w, part.h - part.y - 1),
    ];
    let rows: Vec<_> = rows
        .into_iter()
        .filter(|(_, w, h)| *w > 0 && *h > 0)
        .collect();
    for (start, w, h) in &rows {
        lay(wall, *start, *w, *h);
    }
    for (start, ..) in rows {
        expand(wall, start);
    }
}

/// Columns and rows of a screen of `w` by `h` blocks; `scale` counts halves (`setTextScale`).
pub fn characters(w: i32, h: i32, scale: i32) -> (i32, i32) {
    let size = scale as f32 * 0.5 * PIXEL;
    let fits = |blocks: i32, cell: f32| {
        let room = blocks as f32 - 2.0 * (BORDER + MARGIN);
        ((room / (size * cell)).round() as i32).max(1)
    };
    (fits(w, 6.0), fits(h, 9.0))
}

/// The character (from 1) at a point of the front: blocks from the left and from the top. None: on the case.
pub fn touched(term: &Terminal, w: i32, h: i32, x: f32, y: f32) -> Option<(i32, i32)> {
    let inside = |at: f32, blocks: i32| (BORDER..=blocks as f32 - BORDER).contains(&at);
    if !inside(x, w) || !inside(y, h) {
        return None;
    }
    let cell = |at: f32, blocks: i32, count: i32| {
        let size = (blocks as f32 - 2.0 * (BORDER + MARGIN)) / count as f32;
        (((at - BORDER - MARGIN) / size + 1.0).max(1.0) as i32).min(count)
    };
    Some((cell(x, w, term.width), cell(y, h, term.height)))
}
