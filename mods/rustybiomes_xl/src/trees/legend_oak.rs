use super::{Axis, Cell, Corner, Dice, Piece, Plan, Pos, View};

const QUARTERS: [(Corner, i32, i32); 4] = [
    (Corner::NorthWest, 0, 0),
    (Corner::NorthEast, 1, 0),
    (Corner::SouthWest, 0, 1),
    (Corner::SouthEast, 1, 1),
];
const BENDS: [Bend; 3] = [Bend::Left, Bend::Straight, Bend::Right];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bend {
    Left,
    Straight,
    Right,
}

impl Bend {
    fn sign(self) -> i32 {
        match self {
            Bend::Left => -1,
            Bend::Straight => 0,
            Bend::Right => 1,
        }
    }
}

#[derive(Clone, Copy)]
enum Pace {
    Bent,
    Steady,
}

#[derive(Clone, Copy)]
struct Walk {
    size: i32,
    len: i32,
    pace: Pace,
    spawn_one_in: u32,
    div: i32,
    min: i32,
}

struct Grower<'a> {
    view: &'a dyn View,
    dice: &'a mut dyn Dice,
    plan: Plan,
}

pub fn grow(view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    if view.cell(shift(base, [0, -1, 0])) != Cell::Soil {
        return None;
    }
    let height = 3 + dice.below(4) as i32;
    let size = 15 + dice.below(25) as i32;
    let mut grower = Grower {
        view,
        dice,
        plan: Plan::default(),
    };
    grower.ground(base);
    grower.trunk(base, height);
    let top = shift(base, [0, height, 0]);
    for x in BENDS {
        for z in BENDS {
            if x != Bend::Straight || z != Bend::Straight {
                grower.crown(top, (x, z), size);
            }
        }
    }
    Some(grower.plan)
}

impl Grower<'_> {
    fn ground(&mut self, base: Pos) {
        for &(_, dx, dz) in &QUARTERS {
            self.plan.put(shift(base, [dx, -1, dz]), Piece::Soil);
        }
    }

    fn trunk(&mut self, base: Pos, height: i32) {
        for k in 0..=height {
            for &(corner, dx, dz) in &QUARTERS {
                self.plan
                    .put(shift(base, [dx, k, dz]), Piece::Quarter(corner, Axis::Y));
            }
        }
    }

    fn crown(&mut self, top: Pos, bend: (Bend, Bend), size: i32) {
        let start = shift(top, [2 * bend.0.sign(), 0, 2 * bend.1.sign()]);
        let walks = [
            Walk {
                size,
                len: size,
                pace: Pace::Bent,
                spawn_one_in: 4,
                div: 2,
                min: -1,
            },
            Walk {
                size,
                len: 2 * size / 3,
                pace: Pace::Steady,
                spawn_one_in: 6,
                div: 3,
                min: size / 3,
            },
            Walk {
                size,
                len: size / 3,
                pace: Pace::Steady,
                spawn_one_in: 6,
                div: 6,
                min: size / 6,
            },
        ];
        for walk in walks {
            self.walk(start, bend, walk);
        }
    }

    fn walk(&mut self, start: Pos, bend: (Bend, Bend), walk: Walk) {
        let mut at = start;
        let mut axis = Axis::Y;
        for length in 0..walk.len {
            if self.rises(walk, length) {
                at = shift(at, [0, 1, 0]);
            }
            self.plan.put(at, Piece::Log(axis));
            if length == walk.len - 1 || self.chance(3) {
                self.leaf_node(at);
            }
            let step = self.bend_step(bend);
            at = shift(at, step);
            axis = axis_of(step, axis);
            if length > walk.min && self.chance(walk.spawn_one_in) {
                self.secondary(at, bend, walk.size / walk.div - length / walk.div);
            }
        }
    }

    fn rises(&mut self, walk: Walk, length: i32) -> bool {
        match walk.pace {
            Pace::Steady => true,
            Pace::Bent if length < walk.size / 3 => self.chance(4),
            Pace::Bent if length < 2 * walk.size / 3 => self.chance(2),
            Pace::Bent => true,
        }
    }

    fn secondary(&mut self, at: Pos, bend: (Bend, Bend), len: i32) {
        for branch in 0..2 {
            self.sub_walk(at, bend, branch, len);
        }
    }

    fn sub_walk(&mut self, start: Pos, bend: (Bend, Bend), branch: usize, len: i32) {
        let mut at = start;
        let mut axis = Axis::Y;
        for length in 0..len {
            if self.chance(2) {
                at = shift(at, [0, 1, 0]);
            }
            self.plan.put(at, Piece::Log(axis));
            if length == len - 1 || self.chance(4) {
                self.leaf_node(at);
            }
            let step = self.sub_step(bend, branch);
            at = shift(at, step);
            axis = axis_of(step, axis);
        }
    }

    fn sub_step(&mut self, bend: (Bend, Bend), branch: usize) -> [i32; 3] {
        let (x, z) = bend;
        let outward = if branch == 0 { 1 } else { -1 };
        match (x, z) {
            (Bend::Straight, _) => [outward * self.two(), 0, z.sign() * self.two()],
            (_, Bend::Straight) => [x.sign() * self.two(), 0, outward * self.two()],
            _ if branch == 0 => [0, 0, z.sign() * self.two()],
            _ => [x.sign() * self.two(), 0, 0],
        }
    }

    fn bend_step(&mut self, bend: (Bend, Bend)) -> [i32; 3] {
        [self.axis_step(bend.0), 0, self.axis_step(bend.1)]
    }

    fn axis_step(&mut self, bend: Bend) -> i32 {
        match bend {
            Bend::Straight => self.dice.below(3) as i32 - 1,
            Bend::Right => self.two(),
            Bend::Left => -self.two(),
        }
    }

    fn two(&mut self) -> i32 {
        self.dice.below(2) as i32
    }

    fn chance(&mut self, one_in: u32) -> bool {
        self.dice.below(one_in) == 0
    }

    fn leaf_node(&mut self, centre: Pos) {
        for dy in -1..=1 {
            for dx in -3..=3 {
                for dz in -3..=3 {
                    if in_cluster(dy, dx, dz) {
                        self.leaf(shift(centre, [dx, dy, dz]));
                    }
                }
            }
        }
    }

    fn leaf(&mut self, at: Pos) {
        if matches!(self.view.cell(at), Cell::Air | Cell::Plant) && !self.plan.holds(at) {
            self.plan.put(at, Piece::Leaves);
        }
    }
}

fn in_cluster(dy: i32, dx: i32, dz: i32) -> bool {
    let (ax, az) = (dx.abs(), dz.abs());
    if dy == 0 {
        !(dx == 0 && dz == 0) && !matches!((ax, az), (3, 3) | (3, 2) | (2, 3))
    } else {
        ax < 3 && az < 3 && !(ax == 2 && az == 2)
    }
}

fn axis_of(step: [i32; 3], previous: Axis) -> Axis {
    if step[0] != 0 {
        Axis::X
    } else if step[2] != 0 {
        Axis::Z
    } else {
        previous
    }
}

fn shift(p: Pos, d: [i32; 3]) -> Pos {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}
