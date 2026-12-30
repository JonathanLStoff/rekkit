//! The guide's triangle, pentagon, hexagon and octagon: a regular outline in x
//! and z over the height of the box, as `ShapeEquilateral2dGenerator` draws it.
//!
//! Only a part of the outline is drawn; the rest is its mirror image around
//! the guide itself, not around the middle of the box. So a box with unlike
//! sides gives the odd outlines of the original, some of them reaching past
//! the shorter side.

use super::shape_solids::{Bounds, Cell};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// How much of the outline is drawn and how the rest follows from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Symmetry {
    Two,
    Four,
    Eight,
}

type Point = (i32, i32);

impl Symmetry {
    fn of(sides: u32) -> Self {
        match sides % 4 {
            0 => Self::Eight,
            2 => Self::Four,
            _ => Self::Two,
        }
    }

    fn angle_limit(self) -> f64 {
        match self {
            Self::Two => PI,
            Self::Four => FRAC_PI_2,
            Self::Eight => FRAC_PI_4,
        }
    }

    /// The corner after the last drawn one: that one's mirror image.
    fn mirror_last(self, (x, z): Point) -> Point {
        match self {
            Self::Two => (x, -z),
            Self::Four => (-x, z),
            Self::Eight => (z, x),
        }
    }

    /// The point and its images, or none when it lies outside the drawn part.
    fn images(self, (x, z): Point, set: &mut impl FnMut(Point)) {
        match self {
            Self::Two if z >= 0 => [(x, z), (x, -z)].into_iter().for_each(set),
            Self::Four if x >= 0 && z >= 0 => {
                [(x, z), (x, -z), (-x, z), (-x, -z)]
                    .into_iter()
                    .for_each(set);
            }
            Self::Eight if x >= z => [(x, z), (z, x)]
                .into_iter()
                .flat_map(|(a, b)| [(a, b), (a, -b), (-a, b), (-a, -b)])
                .for_each(set),
            _ => {}
        }
    }
}

/// `Math.round`: a half goes up, also below 0.
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

/// `GeometryUtils.line2D`: every point from `from` to `to`, both included.
fn line((mut x, mut z): Point, to: Point, set: &mut impl FnMut(Point)) {
    let (dx, dz) = ((to.0 - x).abs(), -(to.1 - z).abs());
    let step_x = if x < to.0 { 1 } else { -1 };
    let step_z = if z < to.1 { 1 } else { -1 };
    let mut err = dx + dz;
    loop {
        set((x, z));
        if (x, z) == to {
            return;
        }
        let twice = 2 * err;
        if twice >= dz {
            err += dz;
            x += step_x;
        }
        if twice <= dx {
            err += dx;
            z += step_z;
        }
    }
}

/// The outline with `sides` corners (3 or more), over the whole height.
pub fn polygon(b: &Bounds, sides: u32, set: &mut impl FnMut(Cell)) {
    let symmetry = Symmetry::of(sides);
    let middle = |axis: usize| f64::from(b.max[axis] + b.min[axis]) / 2.0;
    let radius = |axis: usize| f64::from(b.max[axis] - b.min[axis]) / 2.0;
    let mut corners: Vec<Point> = (0..sides)
        .map(|i| 2.0 * PI * f64::from(i) / f64::from(sides))
        .take_while(|angle| *angle <= symmetry.angle_limit())
        .map(|angle| {
            (
                round(middle(0) + radius(0) * angle.cos()),
                round(middle(2) + radius(2) * angle.sin()),
            )
        })
        .collect();
    if let Some(last) = corners.last().copied() {
        corners.push(symmetry.mirror_last(last));
    }
    for pair in corners.windows(2) {
        line(pair[0], pair[1], &mut |point| {
            symmetry.images(point, &mut |(x, z)| {
                (b.min[1]..=b.max[1]).for_each(|y| set([x, y, z]));
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::shape_solids::unique;
    use super::*;

    fn made(b: &Bounds, sides: u32) -> Vec<Cell> {
        let mut out = Vec::new();
        polygon(b, sides, &mut |c| out.push(c));
        unique(out)
    }

    /// 9 wide, 1 high.
    fn flat() -> Bounds {
        Bounds::from_half_axes([4, 0, 4], [4, 0, 4])
    }

    #[test]
    fn small_outlines_by_hand() {
        // Triangle: corners (4, 0) and (-2, +-3); 13 cells on the two long
        // sides, 5 more between the left corners.
        assert_eq!(made(&flat(), 3).len(), 18);
        // Pentagon: (4, 0), (1, 4), (-3, 2): 9 cells off the axis, 2 on it.
        assert_eq!(made(&flat(), 5).len(), 20);
        // Hexagon: (4, 0), (2, 3): 2 + 4 + 4 + 4 + 4 + 2.
        assert_eq!(made(&flat(), 6).len(), 20);
        // Octagon: (4, 0), (4, 1), (3, 2), (3, 3): 4 + 8 + 8 + 4.
        assert_eq!(made(&flat(), 8).len(), 24);
    }

    #[test]
    fn the_height_repeats_the_outline() {
        let tall = Bounds::from_half_axes([4, 2, 4], [4, 1, 4]);
        for sides in [3, 5, 6, 8] {
            assert_eq!(made(&tall, sides).len(), 4 * made(&flat(), sides).len());
        }
    }

    #[test]
    fn outlines_are_closed_and_inside_the_box() {
        for n in 2..=20 {
            let b = Bounds::from_half_axes([n, 0, n], [n, 0, n]);
            for sides in [3, 5, 6, 8] {
                let cells = made(&b, sides);
                for c in &cells {
                    assert!(
                        c[0].abs() <= n && c[2].abs() <= n,
                        "{sides} sides, {n}: {c:?}"
                    );
                    let beside = cells
                        .iter()
                        .filter(|o| *o != c && (o[0] - c[0]).abs() <= 1 && (o[2] - c[2]).abs() <= 1)
                        .count();
                    assert!(beside >= 2, "{sides} sides, {n}: open at {c:?}");
                }
            }
        }
    }

    #[test]
    fn mirrors_follow_the_side_count() {
        let same = |cells: &[Cell], image: fn(Cell) -> Cell| {
            unique(cells.iter().copied().map(image).collect()) == cells
        };
        for (sides, four, eight) in [
            (3, false, false),
            (5, false, false),
            (6, true, false),
            (8, true, true),
        ] {
            let cells = made(&flat(), sides);
            assert!(same(&cells, |[x, y, z]| [x, y, -z]), "{sides}");
            assert_eq!(same(&cells, |[x, y, z]| [-x, y, z]), four, "{sides}");
            assert_eq!(same(&cells, |[x, y, z]| [z, y, x]), eight, "{sides}");
        }
    }

    #[test]
    fn a_box_of_one_cell_is_one_cell() {
        let dot = Bounds::from_half_axes([0; 3], [0; 3]);
        for sides in [3, 5, 6, 8] {
            assert_eq!(made(&dot, sides), [[0, 0, 0]]);
        }
    }
}
