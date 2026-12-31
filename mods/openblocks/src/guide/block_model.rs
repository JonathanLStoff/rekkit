//! How a guide stands: the twelve orientations of the original's `THREE_FOUR_DIRECTIONS`
//! (`BlockRotationMode` 259-272, `Orientation`), kept in the block state as `facing`, where the
//! guide's own top points, and `turn`, the place among the four with that top.

pub type Axis = [i32; 3];

const PX: Axis = [1, 0, 0];
const NX: Axis = [-1, 0, 0];
const PY: Axis = [0, 1, 0];
const NY: Axis = [0, -1, 0];
const PZ: Axis = [0, 0, 1];
const NZ: Axis = [0, 0, -1];

/// Each top, and where the guide's own east points at the turns 0 to 3.
const VALID: [(&str, Axis, [Axis; 4]); 3] = [
    ("up", PY, [PX, NX, PZ, NZ]),
    ("west", NX, [PY, NY, PZ, NZ]),
    ("north", NZ, [PX, NX, PY, NY]),
];
const TURNS: [&str; 4] = ["0", "1", "2", "3"];

/// Where the guide's own east, top and south point in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Orientation {
    x: Axis,
    y: Axis,
    z: Axis,
}

impl Default for Orientation {
    fn default() -> Self {
        Self::new(PX, PY)
    }
}

impl Orientation {
    fn new(x: Axis, y: Axis) -> Self {
        let z = [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ];
        Self { x, y, z }
    }

    /// By the block state's `facing` and `turn`; as a guide on the floor for any other.
    pub fn of(facing: &str, turn: &str) -> Self {
        let at = TURNS.iter().position(|name| *name == turn);
        VALID
            .iter()
            .find(|(name, ..)| *name == facing)
            .zip(at)
            .map(|((_, top, easts), at)| Self::new(easts[at], *top))
            .unwrap_or_default()
    }

    /// `facing` and `turn`; none for an orientation a guide cannot have.
    pub fn names(&self) -> Option<(&'static str, &'static str)> {
        let (name, _, easts) = VALID.iter().find(|(_, top, _)| *top == self.y)?;
        let at = easts.iter().position(|east| *east == self.x)?;
        Some((name, TURNS[at]))
    }

    /// As it is placed on this side of a block.
    pub fn placed_on(side: Axis) -> Self {
        let top = match side {
            PX | NX => "west",
            PZ | NZ => "north",
            _ => "up",
        };
        Self::of(top, "0")
    }

    /// Turned a quarter around its own top, or the other way round (`Orientation.rotateAround`
    /// `POS_Y` and `NEG_Y`); none when a guide cannot stand so.
    pub fn turned(&self, around_top: bool) -> Option<Self> {
        let east = if around_top {
            self.z
        } else {
            self.z.map(|v| -v)
        };
        let turned = Self::new(east, self.y);
        turned.names().map(|_| turned)
    }

    /// How it stands after a tool was used on this side of it (`calculateToolRotation`): a quarter
    /// further when its top is there, a quarter back when its bottom is, else as if placed there.
    pub fn clicked(&self, side: Axis) -> Option<Self> {
        if side == self.y {
            self.turned(true)
        } else if side == self.y.map(|v| -v) {
            self.turned(false)
        } else {
            Some(Self::placed_on(side))
        }
    }

    /// How a guide stands in a structure that is turned or mirrored: `change` leads each way of
    /// the old place to its new one. A guide cannot stand in every way and none is its own mirror
    /// image, so of those along the same lines it is the one with the most ways right: first the
    /// upright one, then its top, then its east.
    pub fn nearest_to(&self, change: impl Fn(Axis) -> Axis) -> Self {
        let wanted = [self.x, self.y, self.z].map(&change);
        let all = VALID
            .iter()
            .flat_map(|(_, top, easts)| easts.map(|east| Self::new(east, *top)));
        let right = |stands: &Self| {
            let [x, y, z] = [stands.x, stands.y, stands.z];
            let upright = [x, y, z]
                .iter()
                .zip(wanted)
                .any(|(way, wanted)| wanted[1] != 0 && *way == wanted);
            [upright, y == wanted[1], x == wanted[0]]
        };
        let along = |stands: &Self| {
            let ways = [stands.x, stands.y, stands.z];
            let same = |(way, wanted): (&Axis, Axis)| way.map(i32::abs) == wanted.map(i32::abs);
            ways.iter().zip(wanted).all(same)
        };
        all.filter(along).max_by_key(right).unwrap_or(*self)
    }

    /// Where a cell of the guide's own space lies around it in the world.
    pub fn to_world(&self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        std::array::from_fn(|i| self.x[i] * x + self.y[i] * y + self.z[i] * z)
    }

    /// A point of the world's block, 0 to 1, in the guide's own space.
    pub fn to_local(&self, point: [f64; 3]) -> [f64; 3] {
        let from_middle = point.map(|v| v - 0.5);
        [self.x, self.y, self.z].map(|axis| {
            let along: f64 = (0..3).map(|i| f64::from(axis[i]) * from_middle[i]).sum();
            along + 0.5
        })
    }

    /// A box of the guide's own space, as low and high corner, in the world's block.
    pub fn box_to_world(&self, corners: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
        let [a, b] = corners.map(|[x, y, z]| {
            let (x, y, z) = (x - 0.5, y - 0.5, z - 0.5);
            let along = |i: usize| {
                f64::from(self.x[i]) * x + f64::from(self.y[i]) * y + f64::from(self.z[i]) * z
            };
            [along(0) + 0.5, along(1) + 0.5, along(2) + 0.5]
        });
        [
            std::array::from_fn(|i| a[i].min(b[i])),
            std::array::from_fn(|i| a[i].max(b[i])),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = (&'static str, &'static str)> {
        ["up", "west", "north"]
            .into_iter()
            .flat_map(|facing| TURNS.map(|turn| (facing, turn)))
    }

    #[test]
    fn the_twelve_states_keep_their_names() {
        for (facing, turn) in all() {
            let stands = Orientation::of(facing, turn);
            assert_eq!(stands.names(), Some((facing, turn)));
        }
        assert_eq!(Orientation::of("up", "0"), Orientation::default());
        assert_eq!(Orientation::of("south", "9"), Orientation::default());
    }

    #[test]
    fn a_tool_reaches_all_twelve() {
        let mut found = vec![Orientation::default()];
        let mut next = 0;
        while next < found.len() {
            for side in [PX, NX, PY, NY, PZ, NZ] {
                let to = found[next].clicked(side).expect("a guide can stand so");
                if !found.contains(&to) {
                    found.push(to);
                }
            }
            next += 1;
        }
        assert_eq!(found.len(), 12);
        for (facing, turn) in all() {
            let stands = Orientation::of(facing, turn);
            let top = (0..4).try_fold(stands, |stands, _| stands.clicked(stands.y));
            assert_eq!(top, Some(stands));
            let there = stands.clicked(stands.y).expect("a quarter");
            assert_eq!(there.clicked(there.y.map(|v| -v)), Some(stands));
        }
    }

    #[test]
    fn the_guide_on_the_floor_is_not_turned() {
        let floor = Orientation::default();
        assert_eq!(floor.to_world([1, 2, 3]), [1, 2, 3]);
        assert_eq!(floor.to_local([0.125, 0.25, 0.75]), [0.125, 0.25, 0.75]);
    }

    #[test]
    fn a_wall_gives_its_facing() {
        // `directionToOrientation`: YP_XN, XP_ZN and XP_YP.
        assert_eq!(Orientation::placed_on(PX).names(), Some(("west", "0")));
        assert_eq!(Orientation::placed_on(NX).names(), Some(("west", "0")));
        assert_eq!(Orientation::placed_on(NZ).names(), Some(("north", "0")));
        assert_eq!(Orientation::placed_on(NY).names(), Some(("up", "0")));
        // Its own top looks north, its own south up.
        let north = Orientation::placed_on(PZ);
        assert_eq!(north.to_world([0, 1, 0]), NZ);
        assert_eq!(north.to_world([0, 0, 1]), PY);
    }

    #[test]
    fn four_turns_lead_back_and_the_two_ways_undo_each_other() {
        for (facing, turn) in all() {
            let start = Orientation::of(facing, turn);
            let mut now = start;
            for _ in 0..4 {
                let next = now.turned(true).expect("a turn around the top");
                assert_eq!(next.turned(false), Some(now));
                assert_eq!(next.names().map(|(facing, _)| facing), Some(facing));
                now = next;
            }
            assert_eq!(now, start);
        }
        // `POS_Y`: the new east is the old south.
        let turned = Orientation::default().turned(true);
        assert_eq!(turned.and_then(|o| o.names()), Some(("up", "2")));
    }

    #[test]
    fn with_a_structure_it_turns_as_far_as_it_can() {
        let quarter = |[x, y, z]: Axis| [-z, y, x];
        let across = |[x, y, z]: Axis| [-x, y, z];
        for (facing, turn) in all() {
            let start = Orientation::of(facing, turn);
            assert_eq!(start.nearest_to(|way| way), start);
            let turned = start.nearest_to(quarter);
            assert_eq!(turned.x[1], start.x[1], "its height stays, turned");
            assert_eq!(turned.y[1], start.y[1]);
            assert_eq!(turned.z[1], start.z[1]);
            let ways = |o: Orientation| [o.x, o.y, o.z];
            // North would be east, where no guide's top points: half a turn more.
            let half = if facing == "north" { -1 } else { 1 };
            for (new, old) in ways(turned).into_iter().zip(ways(start)) {
                let [x, y, z] = quarter(old);
                assert_eq!(new, [x * half, y, z * half]);
            }
            // One way must be wrong in a mirror, never the upright one.
            let mirrored = ways(start.nearest_to(across));
            let wanted = ways(start).map(across);
            let wrong: Vec<_> = (0..3).filter(|i| mirrored[*i] != wanted[*i]).collect();
            assert_eq!(wrong.len(), 1, "{facing} {turn}");
            assert_eq!(wanted[wrong[0]][1], 0);
        }
    }

    #[test]
    fn local_and_world_undo_each_other() {
        for (facing, turn) in all() {
            let stands = Orientation::of(facing, turn);
            let corner = [0.125, 0.25, 0.5];
            let [low, high] = stands.box_to_world([corner, [0.25, 0.375, 0.75]]);
            assert!((0..3).all(|i| low[i] < high[i]));
            let back = [stands.to_local(low), stands.to_local(high)];
            assert_eq!(
                (0..3)
                    .map(|i| back[0][i].min(back[1][i]))
                    .collect::<Vec<_>>(),
                corner
            );
        }
    }
}
