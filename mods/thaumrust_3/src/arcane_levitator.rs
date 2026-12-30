//! Arcane levitator (`TileLifter`, `BlockLifter`): how far it reaches, how it moves what is in its column, and
//! what that costs. Nothing here is saved.

pub const BLOCK: &str = "thaumrust_3:arcane_levitator";

/// Blocks a levitator reaches each way, and what each one stacked behind it adds.
pub const REACH: i32 = 10;
/// Ticks between two measurements when neither the stack nor its redstone changes.
pub const PERIOD: i32 = 200;
/// Entity-ticks that are free; the next one pays.
const FREE: i32 = 100;
/// Vis taken each time.
pub const VIS: i32 = 1;

const LIFT: f64 = 0.1_f32 as f64;
const LIFT_BELOW: f64 = 0.35_f32 as f64;
const CUSHION: f64 = 0.9_f32 as f64;

/// A box in the world, low corner and high corner.
pub type Bounds = [[f64; 3]; 2];

/// Blocks reached each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Range {
    pub above: i32,
    pub below: i32,
}

/// Levitators without redstone that touch this one in a row, each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stack {
    pub above: i32,
    pub below: i32,
}

impl Stack {
    /// `helps(dy)`: whether an unpowered levitator stands `dy` blocks up from this one.
    pub fn count(helps: impl Fn(i32) -> bool) -> Self {
        let row = |step: i32| (1..).take_while(|n| helps(n * step)).count() as i32;
        Self {
            above: row(1),
            below: row(-1),
        }
    }
}

impl Range {
    /// Those below lengthen the way up, those above the way down. `solid(dy)`: an opaque full cube is there.
    /// `levitator(dy)`: a levitator is, with or without redstone. The original's counts as opaque
    /// (`BlockLifter` changes only how it is drawn), so in a stack only the top one lifts and only the bottom
    /// one cushions.
    pub fn measure(
        stack: Stack,
        solid: impl Fn(i32) -> bool,
        levitator: impl Fn(i32) -> bool,
    ) -> Self {
        let way = |helpers: i32, step: i32| {
            let max = REACH * (1 + helpers);
            (1..=max)
                .take_while(|n| !solid(n * step) && !levitator(n * step))
                .count() as i32
        };
        Self {
            above: way(stack.below, 1),
            below: way(stack.above, -1),
        }
    }

    /// Where it lifts.
    pub fn lifts(self, pos: [i32; 3]) -> Option<Bounds> {
        let [x, y, z] = pos;
        (self.above > 0).then(|| column([x, y + 1, z], y + 1 + self.above))
    }

    /// Where it cushions. As in the original, the box ends under the block next to the levitator.
    pub fn cushions(self, pos: [i32; 3]) -> Option<Bounds> {
        let [x, y, z] = pos;
        (self.below > 0).then(|| column([x, y - 1 - self.below, z], y - 1))
    }
}

fn column([x, y, z]: [i32; 3], top: i32) -> Bounds {
    [[x, y, z].map(f64::from), [x + 1, top, z + 1].map(f64::from)]
}

/// Whether two boxes share more than a side.
pub fn overlap(a: Bounds, b: Bounds) -> bool {
    (0..3).all(|i| a[0][i] < b[1][i] && b[0][i] < a[1][i])
}

/// The upward speed after a tick above a levitator.
pub fn lift(up: f64) -> f64 {
    if up < LIFT_BELOW { up + LIFT } else { up }
}

/// The upward speed after a tick below a levitator.
pub fn cushion(up: f64) -> f64 {
    if up < 0.0 { up * CUSHION } else { up }
}

/// The upward speed one levitator without redstone leaves a body in `body`; `None` outside its columns.
pub fn carried(range: Range, pos: [i32; 3], body: Bounds, up: f64) -> Option<f64> {
    let within = |column: Option<Bounds>| column.is_some_and(|column| overlap(column, body));
    let (lifted, cushioned) = (within(range.lifts(pos)), within(range.cushions(pos)));
    let up = if lifted { lift(up) } else { up };
    match (lifted, cushioned) {
        (false, false) => None,
        (_, true) => Some(cushion(up)),
        (true, false) => Some(up),
    }
}

/// `canBePushed`: the living but bats, boats and carts; never dropped items. An armour stand, which the
/// original's game did not have, cannot be pushed either.
pub fn is_carried(kind: &str, living: bool) -> bool {
    let name = kind.rsplit(':').next().unwrap_or(kind);
    if living {
        return !matches!(name, "bat" | "armor_stand");
    }
    name == "minecart"
        || ["_minecart", "boat", "_raft"]
            .iter()
            .any(|end| name.ends_with(end))
}

/// Adds a tick's bodies, one for each column a body is in, and says whether vis is due.
pub fn is_vis_due(cost: &mut i32, bodies: i32) -> bool {
    *cost += bodies;
    let due = *cost > FREE;
    if due {
        *cost = 0;
    }
    due
}

/// What a levitator keeps while it is loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levitator {
    pub range: Range,
    pub cost: i32,
    stack: Stack,
    /// The tick of the next measurement; `None` before the first.
    due: Option<i32>,
}

impl Levitator {
    /// Whether it has to measure its range at `now`: at first, when the stack changed, and every 200 ticks.
    pub fn must_measure(&self, now: i32, stack: Stack) -> bool {
        self.stack != stack
            || self.due.is_none_or(|due| {
                // A clock set back must not stop it for long.
                let left = due.wrapping_sub(now);
                left <= 0 || left > PERIOD
            })
    }

    pub fn measured(&mut self, now: i32, stack: Stack, range: Range) {
        self.stack = stack;
        self.range = range;
        self.due = Some(now.wrapping_add(PERIOD));
    }

    /// From the numbers the engine keeps with the block entity, none when it was just loaded.
    pub fn from_data(data: &[i32]) -> Self {
        let &[above, below, cost, helpers_above, helpers_below, due] = data else {
            return Self::default();
        };
        Self {
            range: Range { above, below },
            cost,
            stack: Stack {
                above: helpers_above,
                below: helpers_below,
            },
            due: Some(due),
        }
    }

    pub fn to_data(self) -> Vec<i32> {
        let Some(due) = self.due else {
            return Vec::new();
        };
        let Self { range, stack, .. } = self;
        vec![
            range.above,
            range.below,
            self.cost,
            stack.above,
            stack.below,
            due,
        ]
    }
}

/// A sparkle: where, its kind and its gravity.
pub type Sparkle = ([f64; 3], i32, f32);

/// The sparkles of a display tick above and below a levitator without redstone; `draws` are 0 to 1.
pub fn sparkles(pos: [i32; 3], range: Range, draws: [f32; 4]) -> [Option<Sparkle>; 2] {
    let [x, y, z] = pos.map(f64::from);
    let across = |draw: f32| f64::from(0.2 + draw * 0.6);
    let [a, b, c, d] = draws;
    [
        (range.above > 0).then(|| ([x + across(a), y + 1.0, z + across(b)], 3, -0.3)),
        (range.below > 0).then(|| ([x + across(c), y, z + across(d)], 1, 0.3)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [4, 60, -3];

    fn body(y: f64) -> Bounds {
        [[4.2, y, -2.8], [4.8, y + 1.8, -2.2]]
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn reaches_ten_blocks_each_way_and_ten_more_for_each_behind() {
        let open = |_| false;
        let alone = Range::measure(Stack::default(), open, open);
        assert_eq!(
            alone,
            Range {
                above: 10,
                below: 10
            }
        );
        // Two below help upward, one above downward.
        let stack = Stack::count(|dy| matches!(dy, -2 | -1 | 1));
        assert_eq!(stack, Stack { above: 1, below: 2 });
        let range = Range::measure(stack, open, open);
        assert_eq!((range.above, range.below), (30, 20));
        // One that does not help ends the row.
        assert_eq!(Stack::count(|dy| dy == -2 || dy == 2), Stack::default());
    }

    #[test]
    fn stops_at_the_first_solid_cube() {
        let range = Range::measure(Stack::default(), |dy| dy == 4 || dy == -1, |_| false);
        assert_eq!((range.above, range.below), (3, 0));
        assert!(range.cushions(POS).is_none());
        assert_eq!(
            range.lifts(POS),
            Some([[4.0, 61.0, -3.0], [5.0, 64.0, -2.0]])
        );
    }

    #[test]
    fn in_a_stack_the_top_one_lifts_and_the_bottom_one_cushions() {
        // Levitators at 0, 1 and 2, each as it sees the others.
        let ranges = [0, 1, 2].map(|own| {
            let levitator = |dy: i32| dy != 0 && (0..3).contains(&(own + dy));
            Range::measure(Stack::count(levitator), |_| false, levitator)
        });
        assert_eq!(ranges.map(|range| range.above), [0, 0, 30]);
        assert_eq!(ranges.map(|range| range.below), [30, 0, 0]);
        // A body over the stack is lifted, and paid for, once.
        let over = body(63.5);
        let lifting = (0..3).filter(|&n| {
            let [x, y, z] = POS;
            carried(ranges[n as usize], [x, y + n, z], over, 0.0).is_some()
        });
        assert_eq!(lifting.collect::<Vec<_>>(), [2]);
        // One with redstone does not help, but is still in the way.
        let range = Range::measure(Stack::count(|_| false), |_| false, |dy| dy == 1);
        assert_eq!((range.above, range.below), (0, 10));
    }

    #[test]
    fn lifts_to_a_top_speed_and_only_brakes_a_fall() {
        assert!(near(lift(0.0), 0.1));
        assert!(near(lift(-0.5), -0.4));
        assert!(near(lift(0.34), 0.44));
        assert_eq!(lift(0.4), 0.4);
        assert!(near(cushion(-1.0), -0.9));
        assert_eq!(cushion(0.3), 0.3);
    }

    #[test]
    fn carries_only_what_is_in_its_columns() {
        let range = Range {
            above: 10,
            below: 10,
        };
        let up = |y| carried(range, POS, body(y), -0.5);
        assert!(near(up(61.0).unwrap(), -0.4));
        assert!(near(up(70.9).unwrap(), -0.4));
        assert_eq!(up(71.0), None);
        assert!(near(up(49.0).unwrap(), -0.45));
        assert_eq!(up(47.2), None);
        // Beside it.
        let beside = [[5.0, 61.0, -2.8], [5.6, 62.8, -2.2]];
        assert_eq!(carried(range, POS, beside, -0.5), None);
        assert_eq!(carried(Range::default(), POS, body(61.0), 0.0), None);
    }

    #[test]
    fn carries_the_living_boats_and_carts_but_no_items() {
        for kind in ["minecraft:pig", "minecraft:player", "thaumrust_3:wisp"] {
            assert!(is_carried(kind, true), "{kind}");
        }
        for kind in [
            "minecraft:minecart",
            "minecraft:chest_minecart",
            "minecraft:oak_boat",
            "minecraft:oak_chest_boat",
            "minecraft:bamboo_raft",
        ] {
            assert!(is_carried(kind, false), "{kind}");
        }
        for kind in ["minecraft:item", "minecraft:arrow", "minecraft:marker"] {
            assert!(!is_carried(kind, false), "{kind}");
        }
        assert!(!is_carried("minecraft:bat", true));
        assert!(!is_carried("minecraft:armor_stand", true));
    }

    #[test]
    fn pays_every_101_entity_ticks() {
        let mut cost = 0;
        let paid = (0..303).filter(|_| is_vis_due(&mut cost, 1)).count();
        assert_eq!((paid, cost), (3, 0));
        // Five bodies: every 21 ticks, and what is over is forgiven.
        let first = (1..).find(|_| is_vis_due(&mut cost, 5));
        assert_eq!((first, cost), (Some(21), 0));
        assert!(!is_vis_due(&mut cost, 0));
    }

    #[test]
    fn measures_at_first_on_a_change_and_every_200_ticks() {
        let mut one = Levitator::from_data(&[]);
        let alone = Stack::default();
        assert!(one.must_measure(5, alone));
        let range = Range {
            above: 10,
            below: 3,
        };
        one.measured(5, alone, range);
        assert!(!one.must_measure(6, alone));
        assert!(!one.must_measure(204, alone));
        assert!(one.must_measure(205, alone));
        assert!(one.must_measure(6, Stack { above: 0, below: 1 }));
        assert!(one.must_measure(-5000, alone));
        one.cost = 7;
        assert_eq!(Levitator::from_data(&one.to_data()), one);
        assert!(Levitator::default().to_data().is_empty());
    }

    #[test]
    fn sparkles_where_it_reaches() {
        let range = Range { above: 1, below: 0 };
        let [above, below] = sparkles(POS, range, [0.0, 0.5, 0.0, 0.0]);
        let (at, kind, gravity) = above.unwrap();
        assert!(near(at[0], 4.2) && at[1] == 61.0 && near(at[2], -2.5));
        assert_eq!((kind, gravity), (3, -0.3));
        assert!(below.is_none());
        let [above, below] = sparkles(POS, Range { above: 0, below: 1 }, [0.0; 4]);
        let (at, kind, gravity) = below.unwrap();
        assert!(above.is_none());
        assert_eq!((at[1], kind, gravity), (60.0, 1, 0.3));
    }
}
