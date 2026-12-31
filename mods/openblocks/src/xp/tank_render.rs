//! How a tank looks: a thin frame around tanks that are joined, and the fluid in them, whose
//! surface waves and slopes to the tanks beside (`BlockTankRenderer`, `TileEntityTankRenderer`).

use rekkit_core::fluid::FluidTank;

use crate::xp::tank_fluid::accepts;

type Cell = [i32; 3];
type Point = [f32; 3];

/// Half the thickness of a frame's edge.
const EDGE: f32 = 0.01;

/// The twelve edges as the two sides they join; those marked are also there where the two sides
/// have no tank but the one across the edge does. Two opposite edges must not both be drawn there.
const EDGES: [(Cell, Cell, bool); 12] = [
    ([0, 0, 1], [0, -1, 0], false),
    ([0, 0, -1], [0, -1, 0], false),
    ([0, 0, 1], [0, 1, 0], true),
    ([0, 0, -1], [0, 1, 0], true),
    ([1, 0, 0], [0, 0, -1], false),
    ([-1, 0, 0], [0, 0, -1], false),
    ([1, 0, 0], [0, 0, 1], true),
    ([-1, 0, 0], [0, 0, 1], true),
    ([1, 0, 0], [0, -1, 0], false),
    ([-1, 0, 0], [0, -1, 0], false),
    ([1, 0, 0], [0, 1, 0], true),
    ([-1, 0, 0], [0, 1, 0], true),
];

fn plus(a: Cell, b: Cell) -> Cell {
    std::array::from_fn(|i| a[i] + b[i])
}

/// The boxes (low, high) of the frame's edges. `joined` tells which places around, from the tank,
/// have a tank it is joined to.
pub fn frame(joined: impl Fn(Cell) -> bool) -> Vec<[Point; 2]> {
    let drawn = |&(a, b, marked): &(Cell, Cell, bool)| {
        let (first, second, across) = (joined(a), joined(b), joined(plus(a, b)));
        match (first, second) {
            (false, false) => marked || !across,
            (true, true) => !across,
            _ => false,
        }
    };
    let edge = |(a, b, _): (Cell, Cell, bool)| {
        let side = plus(a, b);
        let low = side.map(|s| if s > 0 { 1.0 } else { 0.0 } - EDGE);
        let high = side.map(|s| if s < 0 { 0.0 } else { 1.0 } + EDGE);
        [low, high]
    };
    EDGES.into_iter().filter(|e| drawn(e)).map(edge).collect()
}

/// Whether two tanks are drawn as one: a tank with nothing in it joins every other.
pub fn joins(own: &FluidTank, other: &FluidTank) -> bool {
    own.fluid_id().is_none_or(|fluid| accepts(other, fluid))
}

/// A face of the fluid: its corners from the top left on, against the clock as seen from outside,
/// and the part of the sprite on it (left, top, right, bottom, 0 to 1).
pub type Face = ([Point; 4], [f32; 4]);

/// Nearly empty and nearly full are drawn as a tenth and as full.
fn shown(level: f32) -> f32 {
    match level {
        l if l <= 0.1 => 0.1,
        l if l >= 0.9 => 1.0,
        l => l,
    }
}

fn wave(time: f64, place: f64) -> f32 {
    ((time * 0.1 + place * 0.5).sin() * 0.01) as f32
}

fn level(tank: &FluidTank) -> f32 {
    tank.amount_mb() as f32 / tank.capacity_mb.max(1) as f32
}

/// The faces of the fluid in the tank `own` at `pos`. `around` has the tanks at places from it,
/// `time` is in ticks.
pub fn fluid<T: AsRef<FluidTank>>(
    own: &FluidTank,
    pos: Cell,
    around: impl Fn(Cell) -> Option<T>,
    time: f64,
) -> Vec<Face> {
    let Some(fluid) = own.fluid_id() else {
        return Vec::new();
    };
    let same = |to: Cell| around(to).filter(|other| other.as_ref().fluid_id() == Some(fluid));
    let place = pos.map(f64::from);
    // The height of a corner is that of the tanks which meet in it; an empty one draws it down.
    let corner = |x: i32, z: i32| {
        let mut sum = level(own);
        let mut count = 1.0;
        for to in [[x, 0, 0], [0, 0, z], [x, 0, z]] {
            let Some(other) = around(to) else { continue };
            let other = other.as_ref();
            if other.contents.is_none() {
                return 0.0;
            }
            if other.fluid_id() == Some(fluid) {
                sum += level(other);
                count += 1.0;
            }
        }
        let at = place[0] + place[1] + place[2] + f64::from(x + z) / 2.0;
        // A tenth or full first, and the wave on that: next to nothing still waves.
        shown(shown(sum / count) + wave(time, at))
    };
    let (ne, nw) = (corner(1, -1), corner(-1, -1));
    let (se, sw) = (corner(1, 1), corner(-1, 1));
    let centre = shown(level(own) + wave(time, place.iter().sum()));

    let mut faces = Vec::new();
    // The sprite stands on its head on the sides: it grows with the fluid.
    let mut side = |to: Cell, a: Point, b: Point| {
        if same(to).is_none() {
            let foot = |p: Point| [p[0], 0.0, p[2]];
            faces.push((
                [foot(a), a, b, foot(b)],
                [0.0, 0.0, 1.0, (a[1] + b[1]) / 2.0],
            ));
        }
    };
    side([0, 0, -1], [0.0, nw, 0.0], [1.0, ne, 0.0]);
    side([0, 0, 1], [1.0, se, 1.0], [0.0, sw, 1.0]);
    side([1, 0, 0], [1.0, ne, 0.0], [1.0, se, 1.0]);
    side([-1, 0, 0], [0.0, sw, 1.0], [0.0, nw, 0.0]);

    let full = |tank: &FluidTank| tank.amount_mb() >= tank.capacity_mb;
    if !(full(own) && same([0, 1, 0]).is_some()) {
        // Heights at (u, v) in halves, where x = 1 - v and z = u: a hip roof from the centre.
        let heights = [
            [ne, (ne + nw) / 2.0, nw],
            [(ne + se) / 2.0, centre, (nw + sw) / 2.0],
            [se, (se + sw) / 2.0, sw],
        ];
        let point = |u: usize, v: usize| [1.0 - v as f32 / 2.0, heights[u][v], u as f32 / 2.0];
        for (u, v) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let part = [u, v, u + 1, v + 1].map(|half| half as f32 / 2.0);
            let quarter = [
                point(u, v),
                point(u, v + 1),
                point(u + 1, v + 1),
                point(u + 1, v),
            ];
            faces.push((quarter, part));
        }
    }
    if !same([0, -1, 0]).is_some_and(|below| full(below.as_ref())) {
        let floor = [[1.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0; 3], [1.0, 0.0, 0.0]];
        faces.push((floor, [0.0, 0.0, 1.0, 1.0]));
    }
    faces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xp::tank_fluid::stored;
    use std::rc::Rc;

    const XP: &str = "openblocks:xpjuice";

    fn tank(fluid: &str, mb: i64) -> Rc<FluidTank> {
        Rc::new(stored(fluid, mb, 16_000))
    }

    fn nothing(_: Cell) -> Option<Rc<FluidTank>> {
        None
    }

    fn up(face: &Face) -> f32 {
        let [a, b, c, _] = face.0;
        let (p, q): (Point, Point) = (
            std::array::from_fn(|i| b[i] - a[i]),
            std::array::from_fn(|i| c[i] - b[i]),
        );
        p[2] * q[0] - p[0] * q[2]
    }

    #[test]
    fn a_tank_alone_has_its_twelve_edges() {
        let edges = frame(|_| false);
        assert_eq!(edges.len(), 12);
        for (i, edge) in edges.iter().enumerate() {
            let long = (0..3).filter(|&a| edge[1][a] - edge[0][a] > 1.0).count();
            assert_eq!(long, 1, "{edge:?}");
            assert!(edges[..i].iter().all(|other| other != edge));
        }
    }

    #[test]
    fn joined_tanks_have_no_edges_between_them() {
        // One above: neither draws the ring where they meet.
        assert_eq!(frame(|to| to == [0, 1, 0]).len(), 8);
        assert_eq!(frame(|to| to == [0, -1, 0]).len(), 8);
        // Inside a block of tanks: none at all.
        assert_eq!(frame(|_| true).len(), 0);
        // In an inner corner the edge is there.
        let inner = frame(|to| to == [1, 0, 0] || to == [0, 1, 0]);
        assert!(inner.contains(&[[0.99, 0.99, -0.01], [1.01, 1.01, 1.01]]));
        // Of two tanks that only meet in an edge, one draws it.
        let count = |to: Cell| frame(move |at| at == to).len();
        assert_eq!(count([1, 1, 0]) + count([-1, -1, 0]), 23);
    }

    #[test]
    fn an_empty_tank_joins_all_and_another_fluid_none() {
        let (none, xp, water) = (tank("", 0), tank(XP, 5), tank("minecraft:water", 5));
        assert!(joins(&none, &xp) && joins(&xp, &none) && joins(&xp, &xp));
        assert!(!joins(&xp, &water));
    }

    #[test]
    fn an_empty_tank_shows_no_fluid() {
        assert!(fluid(&tank("", 0), [0; 3], nothing, 0.0).is_empty());
    }

    #[test]
    fn half_a_tank_alone_has_all_its_faces() {
        let faces = fluid(&tank(XP, 8000), [3, 4, 5], nothing, 12.5);
        assert_eq!(faces.len(), 4 + 4 + 1);
        let heights = faces.iter().flat_map(|f| f.0).map(|p| p[1]);
        assert!(heights
            .clone()
            .all(|y| y == 0.0 || (y - 0.5).abs() <= 0.011));
        assert!(faces[4..8].iter().all(|top| up(top) > 0.0));
        assert!(up(&faces[8]) < 0.0);
    }

    #[test]
    fn little_and_nearly_all_are_drawn_as_a_tenth_and_as_full() {
        let top = |mb| fluid(&tank(XP, mb), [0; 3], nothing, 0.0)[4].0[0][1];
        assert_eq!((top(1), top(15_000)), (0.1, 1.0));
    }

    #[test]
    fn the_corners_wave_near_empty_and_stand_still_near_full() {
        let corners = |mb, time| {
            let faces = fluid(&tank(XP, mb), [0; 3], nothing, f64::from(time));
            [faces[4].0[0][1], faces[4].0[2][1]]
        };
        let highest = (0..100).map(|time| corners(100, time)[0]);
        assert!(highest.fold(0.0, f32::max) > 0.109);
        // The middle has what is in the tank under its wave: far below a tenth.
        assert!((0..100).all(|time| corners(100, time)[1] == 0.1));
        // Nine tenths, which a wave alone would draw down.
        assert!((0..100).all(|time| corners(14_400, time)[0] == 1.0));
    }

    #[test]
    fn the_same_fluid_has_no_wall_inside_and_one_height_where_it_meets() {
        let (low, high) = (tank(XP, 4000), tank(XP, 12_000));
        let east = |to: Cell| (to == [1, 0, 0]).then(|| high.clone());
        let west = |to: Cell| (to == [-1, 0, 0]).then(|| low.clone());
        let left = fluid(&low, [0; 3], east, 7.0);
        let right = fluid(&high, [1, 0, 0], west, 7.0);
        assert_eq!((left.len(), right.len()), (8, 8));
        // The north wall's east end, and the other's west end.
        assert!((left[0].0[2][1] - right[0].0[1][1]).abs() < 1.0e-5);
        assert!((left[0].0[2][1] - 0.5).abs() <= 0.011);
    }

    #[test]
    fn an_empty_neighbour_draws_the_edge_down() {
        let none = tank("", 0);
        let faces = fluid(
            &tank(XP, 8000),
            [0; 3],
            |to| (to == [1, 0, 0]).then(|| none.clone()),
            0.0,
        );
        assert_eq!(faces[0].0[2], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn a_full_tank_under_the_same_fluid_has_no_lid_and_the_upper_no_floor() {
        let full = tank(XP, 16_000);
        let above = fluid(
            &full,
            [0; 3],
            |to| (to == [0, 1, 0]).then(|| full.clone()),
            0.0,
        );
        let below = fluid(
            &full,
            [0; 3],
            |to| (to == [0, -1, 0]).then(|| full.clone()),
            0.0,
        );
        assert_eq!((above.len(), below.len()), (5, 8));
    }
}
