//! The box-shaped, round and flat shapes of the guide: which cells each one
//! has, as the original's generators set them (`openmods.shapes`,
//! `GeometryUtils`). A generator may name a cell more than once; [`unique`]
//! sorts them and leaves each one in once.

use std::cmp::Ordering;

/// A cell, relative to the guide.
pub type Cell = [i32; 3];

/// The box a shape is made for, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub min: Cell,
    pub max: Cell,
}

impl Bounds {
    /// The box of six half axes, each a size of 0 or more.
    pub fn from_half_axes(neg: Cell, pos: Cell) -> Self {
        Self {
            min: neg.map(|n| -n),
            max: pos,
        }
    }

    fn range(&self, axis: usize) -> std::ops::RangeInclusive<i32> {
        self.min[axis]..=self.max[axis]
    }
}

/// `COORD_COMPARATOR`: y up, then the angle around the guide, then the far
/// ones first, then x and z. Only equal cells compare as equal.
fn compare(a: &(f64, Cell), b: &(f64, Cell)) -> Ordering {
    let flat = |c: &Cell| i64::from(c[0]).pow(2) + i64::from(c[2]).pow(2);
    let ([ax, ay, az], [bx, by, bz]) = (a.1, b.1);
    ay.cmp(&by)
        .then(a.0.total_cmp(&b.0))
        .then_with(|| flat(&b.1).cmp(&flat(&a.1)))
        .then(ax.cmp(&bx))
        .then(az.cmp(&bz))
}

/// The cells in the original's order, each once.
pub fn unique(cells: Vec<Cell>) -> Vec<Cell> {
    let mut keyed: Vec<(f64, Cell)> = cells
        .into_iter()
        .map(|c| (f64::from(c[2]).atan2(f64::from(c[0])), c))
        .collect();
    keyed.sort_unstable_by(compare);
    keyed.dedup_by(|a, b| a.1 == b.1);
    keyed.into_iter().map(|(_, c)| c).collect()
}

/// The 8 corners and the 12 edges, and the 6 walls when `walls` is set.
pub fn cuboid(b: &Bounds, walls: bool, set: &mut impl FnMut(Cell)) {
    let on_end = |axis: usize, v: i32| v == b.min[axis] || v == b.max[axis];
    // A cell belongs to a corner, an edge or a wall by how many of its
    // coordinates lie on an end of the box: 3, 2 or 1.
    let wanted = if walls { 1 } else { 2 };
    for y in b.range(1) {
        for x in b.range(0) {
            let ends = u8::from(on_end(1, y)) + u8::from(on_end(0, x));
            if ends >= wanted {
                b.range(2).for_each(|z| set([x, y, z]));
            } else if ends + 1 >= wanted {
                set([x, y, b.min[2]]);
                set([x, y, b.max[2]]);
            }
        }
    }
}

/// The three lines through the guide.
pub fn axes(b: &Bounds, set: &mut impl FnMut(Cell)) {
    b.range(0).for_each(|x| set([x, 0, 0]));
    b.range(1).for_each(|y| set([0, y, 0]));
    b.range(2).for_each(|z| set([0, 0, z]));
}

/// The three planes through the guide.
pub fn planes(b: &Bounds, set: &mut impl FnMut(Cell)) {
    for y in b.range(1) {
        b.range(2).for_each(|z| set([0, y, z]));
        b.range(0).for_each(|x| set([x, y, 0]));
    }
    for x in b.range(0) {
        b.range(2).for_each(|z| set([x, 0, z]));
    }
}

/// One axis of an ellipse: its middle, its radius, and whether the box has no
/// middle cell there (an even count of cells).
#[derive(Clone, Copy)]
struct Span {
    centre: i32,
    radius: i32,
    skip_middle: bool,
}

impl Span {
    fn new(min: i32, max: i32) -> Self {
        let diff = max - min;
        let skip_middle = diff % 2 != 0;
        Self {
            // Cut towards 0, as the original: with an odd sum below 0 the
            // shape sits one cell further up than the box.
            centre: (min + max) / 2,
            radius: diff / 2 + i32::from(skip_middle),
            skip_middle,
        }
    }

    /// Where the cell `offset` from the middle lies; none for the middle of an
    /// even count, whose two halves close up.
    fn place(&self, offset: i32) -> Option<i32> {
        match offset {
            _ if !self.skip_middle => Some(self.centre + offset),
            0 => None,
            o if o < 0 => Some(self.centre + o + 1),
            o => Some(self.centre + o),
        }
    }

    /// The lower edge of each step from the middle as a part of the radius,
    /// added up step by step as the original does.
    fn steps(&self) -> Vec<f64> {
        let step = 1.0 / (f64::from(self.radius) + 0.5);
        std::iter::successors(Some(0.0), |v| Some(v + step))
            .take(self.radius as usize + 2)
            .collect()
    }
}

/// The shell of the ellipsoid in the box; `half` leaves out the cells before
/// its middle in z (`Octant.SOUTH`).
pub fn sphere(b: &Bounds, half: bool, set: &mut impl FnMut(Cell)) {
    let spans: [Span; 3] = std::array::from_fn(|i| Span::new(b.min[i], b.max[i]));
    let [xs, ys, zs] = spans.map(|s| s.steps());
    let inside =
        |x: usize, y: usize, z: usize| xs[x] * xs[x] + ys[y] * ys[y] + zs[z] * zs[z] <= 1.0;
    let z_signs: &[i32] = if half { &[1] } else { &[1, -1] };
    for x in 0..xs.len() - 1 {
        for y in 0..ys.len() - 1 {
            for z in 0..zs.len() - 1 {
                if !inside(x, y, z) {
                    break;
                }
                if inside(x + 1, y, z) && inside(x, y + 1, z) && inside(x, y, z + 1) {
                    continue;
                }
                for sx in [1, -1] {
                    for sy in [1, -1] {
                        for sz in z_signs {
                            let cell = (
                                spans[0].place(x as i32 * sx),
                                spans[1].place(y as i32 * sy),
                                spans[2].place(z as i32 * sz),
                            );
                            if let (Some(x), Some(y), Some(z)) = cell {
                                set([x, y, z]);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The ellipse in x and z, over the whole height of the box.
pub fn cylinder(b: &Bounds, set: &mut impl FnMut(Cell)) {
    let (span_x, span_z) = (Span::new(b.min[0], b.max[0]), Span::new(b.min[2], b.max[2]));
    let (xs, zs) = (span_x.steps(), span_z.steps());
    let inside = |x: usize, z: usize| xs[x] * xs[x] + zs[z] * zs[z] <= 1.0;
    for x in 0..xs.len() - 1 {
        for z in 0..zs.len() - 1 {
            if !inside(x, z) {
                break;
            }
            if inside(x + 1, z) && inside(x, z + 1) {
                continue;
            }
            for sx in [1, -1] {
                for sz in [1, -1] {
                    if let (Some(x), Some(z)) =
                        (span_x.place(x as i32 * sx), span_z.place(z as i32 * sz))
                    {
                        b.range(1).for_each(|y| set([x, y, z]));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(n: i32) -> Bounds {
        Bounds::from_half_axes([n; 3], [n; 3])
    }

    fn made(make: impl Fn(&mut dyn FnMut(Cell))) -> Vec<Cell> {
        let mut out = Vec::new();
        make(&mut |c| out.push(c));
        unique(out)
    }

    fn mirrored(cells: &[Cell], axis: usize) -> bool {
        let mut other = cells.to_vec();
        other.iter_mut().for_each(|c| c[axis] = -c[axis]);
        unique(other) == cells
    }

    #[test]
    fn cuboid_has_corners_and_edges_only() {
        // 8 corners, 12 edges of 1 cell: a 3x3x3 box.
        assert_eq!(made(|s| cuboid(&cube(1), false, &mut |c| s(c))).len(), 20);
        // 8 + 12 * 15 for the default box of 17.
        let cells = made(|s| cuboid(&cube(8), false, &mut |c| s(c)));
        assert_eq!(cells.len(), 188);
        assert!((0..3).all(|a| mirrored(&cells, a)));
        assert!(cells
            .iter()
            .all(|c| c.iter().filter(|v| v.abs() == 8).count() >= 2));
    }

    #[test]
    fn full_cuboid_adds_the_walls() {
        assert_eq!(made(|s| cuboid(&cube(1), true, &mut |c| s(c))).len(), 26);
        // 17^3 - 15^3
        assert_eq!(made(|s| cuboid(&cube(8), true, &mut |c| s(c))).len(), 1538);
    }

    #[test]
    fn a_flat_box_works() {
        assert_eq!(
            made(|s| cuboid(&cube(0), false, &mut |c| s(c))),
            [[0, 0, 0]]
        );
        let flat = Bounds::from_half_axes([0, 1, 1], [0, 1, 1]);
        assert_eq!(made(|s| cuboid(&flat, true, &mut |c| s(c))).len(), 9);
    }

    #[test]
    fn small_spheres_by_hand() {
        assert_eq!(
            made(|s| sphere(&cube(0), false, &mut |c| s(c))),
            [[0, 0, 0]]
        );
        // The 3x3x3 cube without its 8 corners and its middle.
        let ball = made(|s| sphere(&cube(1), false, &mut |c| s(c)));
        assert_eq!(ball.len(), 18);
        // Half of it: the layers z = 0 (8) and z = 1 (5).
        assert_eq!(made(|s| sphere(&cube(1), true, &mut |c| s(c))).len(), 13);
    }

    #[test]
    fn sphere_and_cylinder_are_symmetric_and_the_dome_is_a_half() {
        let ball = made(|s| sphere(&cube(8), false, &mut |c| s(c)));
        let tube = made(|s| cylinder(&cube(8), &mut |c| s(c)));
        for axis in 0..3 {
            assert!(mirrored(&ball, axis));
            assert!(mirrored(&tube, axis));
        }
        let dome = made(|s| sphere(&cube(8), true, &mut |c| s(c)));
        let half: Vec<Cell> = ball.iter().copied().filter(|c| c[2] >= 0).collect();
        assert_eq!(dome, half);
    }

    #[test]
    fn cylinder_is_a_ring_over_the_height() {
        // The ring of 8 around the middle, 3 high.
        let tube = made(|s| cylinder(&cube(1), &mut |c| s(c)));
        assert_eq!(tube.len(), 24);
        assert!(tube.iter().all(|c| (c[0], c[2]) != (0, 0)));
    }

    #[test]
    fn an_even_box_has_no_middle() {
        // x from -2 to 3: six cells, the two halves alike around 0.5.
        let b = Bounds::from_half_axes([2, 2, 2], [3, 3, 3]);
        let ball = made(|s| sphere(&b, false, &mut |c| s(c)));
        for axis in 0..3 {
            assert_eq!(ball.iter().map(|c| c[axis]).min(), Some(-2));
            assert_eq!(ball.iter().map(|c| c[axis]).max(), Some(3));
            let mut other = ball.clone();
            other.iter_mut().for_each(|c| c[axis] = 1 - c[axis]);
            assert_eq!(unique(other), ball);
        }
        // The other way round the original cuts the middle towards 0 and the
        // shape stands one cell off.
        let b = Bounds::from_half_axes([3, 3, 3], [2, 2, 2]);
        let ball = made(|s| sphere(&b, false, &mut |c| s(c)));
        assert_eq!(ball.iter().map(|c| c[0]).min(), Some(-2));
        assert_eq!(ball.iter().map(|c| c[0]).max(), Some(3));
    }

    #[test]
    fn axes_and_planes_lie_on_the_origin() {
        let lines = made(|s| axes(&cube(8), &mut |c| s(c)));
        assert_eq!(lines.len(), 49);
        assert!(lines
            .iter()
            .all(|c| c.iter().filter(|v| **v == 0).count() >= 2));
        let flats = made(|s| planes(&cube(8), &mut |c| s(c)));
        assert_eq!(flats.len(), 3 * 289 - 3 * 17 + 1);
        assert!(flats.iter().all(|c| c.contains(&0)));
    }

    #[test]
    fn cells_are_sorted_as_the_original_sorts() {
        // y first, then the angle from -PI to PI, then the far one first.
        let given = vec![
            [1, 1, 0],
            [0, 0, 1],
            [1, 0, 0],
            [2, 0, 0],
            [0, 0, -1],
            [1, 0, 0],
        ];
        let sorted = [[0, 0, -1], [2, 0, 0], [1, 0, 0], [0, 0, 1], [1, 1, 0]];
        assert_eq!(unique(given), sorted);
    }
}
