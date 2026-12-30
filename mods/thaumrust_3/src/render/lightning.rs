//! The shape and the life of a bolt (`FXLightningBolt`, `FXLightningBoltCommon`), without the game.

type Vec3 = [f64; 3];

/// Each step halves every segment: how far the middles stray, as a part of length times multiplier, the chance that a
/// branch leaves there, its length as a part of the segment's, and the most degrees it turns off.
const STEPS: [(f64, f32, f64, f64); 7] = [
    (1.0 / 8.0, 0.7, 0.1, 45.0),
    (1.0 / 12.0, 0.5, 0.1, 50.0),
    (1.0 / 17.0, 0.5, 0.1, 55.0),
    (1.0 / 23.0, 0.5, 0.1, 60.0),
    (1.0 / 30.0, 0.0, 0.0, 0.0),
    (1.0 / 34.0, 0.0, 0.0, 0.0),
    (1.0 / 40.0, 0.0, 0.0, 0.0),
];
/// The segments from one end to the other.
const MAIN: u32 = 1 << STEPS.len();
const WIDTH: f64 = 0.03;
/// The duration of a bolt for which the original names none.
pub const DURATION: i32 = 3;
/// Keeps the corner between two segments that nearly turn back from becoming a spike.
const SHARPEST: f64 = 0.2;

#[derive(Clone, Copy, Debug)]
struct Segment {
    from: Vec3,
    to: Vec3,
    /// 1, and half its parent's on each branch.
    light: f32,
    /// Its place on the way from one end to the other.
    number: u32,
    branch: u32,
    /// The segment that ends where this branch starts.
    parent: Option<(u32, u32)>,
}

/// A segment as drawn: the direction of the joint at each end, and how much longer than the width the joint is.
#[derive(Clone, Copy, Debug)]
struct Joined {
    from: Vec3,
    to: Vec3,
    light: f32,
    number: u32,
    starts: bool,
    ends: bool,
    joints: [(Vec3, f64); 2],
}

/// A strip of the glow's sprite, with the part of the sprite at each corner.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub corners: [Vec3; 4],
    pub uv: [[f32; 2]; 4],
    pub light: f32,
}

#[derive(Clone, Debug)]
pub struct Bolt {
    segments: Vec<Joined>,
    /// The ticks it would need to reach its end at a speed of 1.
    reach: i32,
    age: i32,
    max_age: i32,
    speed: i32,
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| a[i] + b[i])
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| a[i] - b[i])
}

fn scale(a: Vec3, by: f64) -> Vec3 {
    a.map(|v| v * by)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: Vec3) -> Vec3 {
    let length = length(a);
    if length > 0.0 {
        scale(a, 1.0 / length)
    } else {
        [0.0; 3]
    }
}

/// `a` turned around `axis`.
fn turn(a: Vec3, degrees: f64, axis: Vec3) -> Vec3 {
    let axis = unit(axis);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let along = scale(axis, dot(axis, a) * (1.0 - cos));
    add(add(scale(a, cos), scale(cross(axis, a), sin)), along)
}

/// Across `a`, and about as long: the original does not make it a unit either.
fn across(a: Vec3) -> Vec3 {
    if a[2] == 0.0 {
        [-a[1], a[0], 0.0]
    } else {
        [0.0, a[2], -a[1]]
    }
}

impl Bolt {
    /// One from `from` to `to`; `draw` gives numbers from 0 to 1. The higher `multiplier`, the more it strays.
    /// It ends at one of `duration` ages, the least of them half of `duration`, rounded up.
    pub fn new(
        from: Vec3,
        to: Vec3,
        speed: i32,
        multiplier: f64,
        duration: i32,
        draw: &mut dyn FnMut() -> f32,
    ) -> Self {
        let long = length(sub(to, from));
        let reach = (long * 3.0) as i32;
        let later = ((draw() * duration as f32) as i32).min(duration - 1);
        Self {
            max_age: duration - duration / 2 + later,
            segments: join(split(from, to, long * multiplier, draw)),
            reach,
            age: -reach,
            speed,
        }
    }

    /// False once it is over.
    pub fn tick(&mut self) -> bool {
        self.age = (self.age + self.speed).min(self.max_age);
        self.age < self.max_age
    }

    /// How strong the wide glow and the narrow core are.
    pub fn alphas(&self) -> [f32; 2] {
        let gone = self.age.max(0) as f32 / self.max_age as f32;
        [(1.0 - gone) * 0.4, 1.0 - gone * 0.5]
    }

    /// What is there of it, the brightest first, seen from `eye` in the direction `look`.
    pub fn strips(&self, partial: f32, eye: Vec3, look: Vec3) -> Vec<Strip> {
        let reach = self.reach.max(1) as f32;
        let shown = ((self.age as f32 + partial + reach) / reach * MAIN as f32) as i32;
        let mut strips = Vec::new();
        for segment in &self.segments {
            if i64::from(segment.number) > i64::from(shown) {
                continue;
            }
            let away = length(sub(eye, segment.from));
            let width = WIDTH * (away / 5.0 + 1.0) * f64::from(1.0 + segment.light) * 0.5;
            let [a, b] = segment
                .joints
                .map(|(way, sharp)| scale(cross(look, way), width / sharp));
            let along = scale(unit(sub(segment.to, segment.from)), width);
            let mut strip = |[from, to]: [Vec3; 2], [a, b]: [Vec3; 2], [u, v]: [f32; 2]| {
                strips.push(Strip {
                    corners: [sub(to, b), sub(from, a), add(from, a), add(to, b)],
                    uv: [[v, 0.0], [u, 0.0], [u, 1.0], [v, 1.0]],
                    light: segment.light,
                });
            };
            strip([segment.from, segment.to], [a, b], [0.5, 0.5]);
            if segment.ends {
                strip([segment.to, add(segment.to, along)], [b, b], [0.5, 0.0]);
            }
            if segment.starts {
                strip([sub(segment.from, along), segment.from], [a, a], [0.0, 0.5]);
            }
        }
        strips
    }
}

fn split(from: Vec3, to: Vec3, stray: f64, draw: &mut dyn FnMut() -> f32) -> Vec<Segment> {
    let mut segments = vec![Segment {
        from,
        to,
        light: 1.0,
        number: 0,
        branch: 0,
        parent: None,
    }];
    let mut branches = 0;
    for (part, chance, short, degrees) in STEPS {
        let mut halves = Vec::with_capacity(segments.len() * 3);
        for whole in segments {
            let way = sub(whole.to, whole.from);
            let aside = turn(across(way), f64::from(draw()) * 360.0, way);
            let aside = scale(aside, (f64::from(draw()) - 0.5) * stray * part);
            let middle = add(add(whole.from, scale(way, 0.5)), aside);
            let number = whole.number * 2;
            let parent = whole.parent.map(|(branch, last)| (branch, last * 2 + 1));
            let first = Segment {
                to: middle,
                number,
                parent,
                ..whole
            };
            let second = Segment {
                from: middle,
                number: number + 1,
                parent: None,
                ..whole
            };
            halves.push(first);
            if draw() < chance {
                let way = sub(second.to, second.from);
                let axis = turn([0.0, way[2], -way[1]], f64::from(draw()) * 360.0, way);
                let angle = (f64::from(draw()) * 0.66 + 0.33) * degrees;
                branches += 1;
                halves.push(Segment {
                    to: add(second.to, scale(turn(way, angle, axis), short)),
                    light: whole.light / 2.0,
                    branch: branches,
                    parent: Some((whole.branch, number)),
                    ..second
                });
            }
            halves.push(second);
        }
        segments = halves;
    }
    segments
}

/// Finds each segment's neighbours, and puts the brightest first.
fn join(mut segments: Vec<Segment>) -> Vec<Joined> {
    segments.sort_by_key(|segment| (segment.branch, segment.number));
    let way = |segment: &Segment| unit(sub(segment.to, segment.from));
    let find = |key: (u32, u32)| {
        let at = segments.binary_search_by_key(&key, |segment| (segment.branch, segment.number));
        at.ok().map(|at| way(&segments[at]))
    };
    let mut joined: Vec<Joined> = segments
        .iter()
        .map(|segment| {
            let own = way(segment);
            let before = segment.number.checked_sub(1);
            let before = segment
                .parent
                .or_else(|| before.map(|number| (segment.branch, number)))
                .and_then(find);
            let after = find((segment.branch, segment.number + 1));
            let joint = |other: Option<Vec3>| match other {
                Some(other) => {
                    // The sine of half the angle between them.
                    let sharp = ((1.0 + dot(own, other)) / 2.0).max(0.0).sqrt();
                    (unit(add(own, other)), sharp.max(SHARPEST))
                }
                None => (own, 1.0),
            };
            Joined {
                from: segment.from,
                to: segment.to,
                light: segment.light,
                number: segment.number,
                starts: before.is_none(),
                ends: after.is_none(),
                joints: [joint(before), joint(after)],
            }
        })
        .collect();
    joined.sort_by(|a, b| b.light.total_cmp(&a.light));
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: Vec3 = [1.0, 2.0, 3.0];
    const TO: Vec3 = [9.0, 4.0, 3.0];

    /// Draws that are spread out, and the same each time.
    fn draws() -> impl FnMut() -> f32 {
        let mut n = 0.0_f32;
        move || {
            n = (n + 0.618_034).fract();
            n
        }
    }

    fn bolt() -> Bolt {
        Bolt::new(FROM, TO, 4, 0.4, DURATION, &mut draws())
    }

    #[test]
    fn its_main_line_goes_from_end_to_end_without_a_gap() {
        let segments = split(FROM, TO, 3.0, &mut draws());
        let mut main: Vec<_> = segments.iter().filter(|s| s.branch == 0).collect();
        main.sort_by_key(|s| s.number);
        assert_eq!(main.len(), MAIN as usize);
        assert_eq!((main[0].from, main[127].to), (FROM, TO));
        assert!(main.windows(2).all(|pair| pair[0].to == pair[1].from));
        assert!(main.iter().any(|s| (s.from[2] - 3.0).abs() > 0.01));
    }

    #[test]
    fn a_branch_leaves_from_its_parent_with_half_the_light() {
        let segments = split(FROM, TO, 3.0, &mut draws());
        let mut branches = 0;
        for start in segments.iter().filter(|s| s.parent.is_some()) {
            branches += 1;
            let key = start.parent;
            let parent = segments.iter().find(|s| key == Some((s.branch, s.number)));
            let parent = parent.expect("its parent is there");
            assert_eq!(parent.to, start.from);
            assert_eq!(parent.light / 2.0, start.light);
        }
        assert!(branches > 0);
    }

    #[test]
    fn it_grows_to_its_end_then_fades() {
        let mut bolt = bolt();
        let eye = [5.0, 3.0, -5.0];
        let look = [0.0, 0.0, 1.0];
        let first = bolt.strips(0.0, eye, look).len();
        let mut ticks = 1;
        while bolt.tick() {
            assert!(bolt.strips(0.0, eye, look).len() > first);
            ticks += 1;
        }
        // 24 ticks of way, 2 to 4 more, 4 a tick.
        assert_eq!(ticks, 7);
        assert_eq!(bolt.alphas(), [0.0, 0.5]);
    }

    #[test]
    fn it_ends_at_an_age_around_its_duration() {
        // A wisp's, the lightning wand's and a node's.
        for (duration, least, most) in [(DURATION, 2, 4), (6, 3, 8), (10, 5, 14)] {
            for (drawn, age) in [(0.0, least), (0.999, most), (1.0, most)] {
                let bolt = Bolt::new(FROM, TO, 5, 0.5, duration, &mut || drawn);
                assert_eq!(bolt.max_age, age, "{duration} {drawn}");
            }
        }
    }

    #[test]
    fn every_corner_is_a_place_even_for_a_bolt_of_no_length() {
        for to in [TO, FROM] {
            let mut bolt = Bolt::new(FROM, to, 4, 0.4, DURATION, &mut draws());
            bolt.tick();
            let strips = bolt.strips(0.5, [5.0, 3.0, -5.0], [0.0, 0.0, 1.0]);
            let mut values = strips.iter().flat_map(|s| s.corners).flatten();
            assert!(values.all(f64::is_finite));
        }
    }

    #[test]
    fn the_line_itself_is_brightest() {
        let strips = bolt().strips(100.0, [5.0, 3.0, -5.0], [0.0, 0.0, 1.0]);
        assert_eq!(strips[0].light, 1.0);
        assert!(strips.windows(2).all(|pair| pair[0].light >= pair[1].light));
    }
}
