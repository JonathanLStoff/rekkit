const PASS_CHANCE: [f64; 7] = [0.7, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0];
const PASS_OFFSET: [f64; 7] = [
    1.0 / 3.0,
    1.0 / 4.0,
    1.0 / 15.0,
    1.0 / 30.0,
    1.0 / 60.0,
    1.0 / 100.0,
    1.0 / 400.0,
];
const PASS_ANGLE: [f64; 4] = [45.0, 50.0, 55.0, 60.0];
const GROW_TICKS_PER_BLOCK: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub brightness: f32,
    pub branch: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub seed: u64,
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }

    fn vector(&mut self) -> [f64; 3] {
        [self.signed(), self.signed(), self.signed()]
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = norm(a);
    (n > 1e-12).then(|| a.map(|c| c / n))
}

fn branch(s: Segment, mid: [f64; 3], pass: usize, rng: &mut Rng) -> Option<Segment> {
    let angle = PASS_ANGLE.get(pass)?.to_radians();
    let u = unit(sub(s.b, s.a))?;
    let r = rng.vector();
    let w = unit(sub(r, u.map(|c| c * dot(r, u))))?;
    let (sin, cos) = angle.sin_cos();
    let half = norm(sub(s.b, s.a)) * 0.5;
    let end = [0, 1, 2].map(|i| mid[i] + (u[i] * cos + w[i] * sin) * half);
    Some(Segment {
        a: mid,
        b: end,
        brightness: s.brightness * 0.5,
        branch: true,
    })
}

fn segment_distance(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub(b, a);
    let len2 = dot(ab, ab);
    let t = if len2 > 0.0 {
        (dot(sub(p, a), ab) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    norm(sub(p, [0, 1, 2].map(|i| a[i] + ab[i] * t)))
}

impl Bolt {
    pub fn length(&self) -> f64 {
        norm(sub(self.end, self.start))
    }

    pub fn segments(&self) -> Vec<Segment> {
        let mut rng = Rng(self.seed);
        let len = self.length();
        let mut segs = vec![Segment {
            a: self.start,
            b: self.end,
            brightness: 1.0,
            branch: false,
        }];
        for (pass, &chance) in PASS_CHANCE.iter().enumerate() {
            let mut next = Vec::with_capacity(segs.len() * 2);
            for s in segs {
                if rng.unit() >= chance {
                    next.push(s);
                    continue;
                }
                let mid = [0, 1, 2]
                    .map(|i| (s.a[i] + s.b[i]) * 0.5 + rng.signed() * PASS_OFFSET[pass] * len);
                next.push(Segment { b: mid, ..s });
                next.push(Segment { a: mid, ..s });
                next.extend(branch(s, mid, pass, &mut rng));
            }
            segs = next;
        }
        for s in &mut segs {
            s.brightness = (0.5 + 0.5 * rng.unit()) as f32 * if s.branch { 0.5 } else { 1.0 };
        }
        segs
    }

    pub fn grow_ticks(&self) -> u32 {
        (self.length() * GROW_TICKS_PER_BLOCK).ceil() as u32
    }

    pub fn fade_ticks(&self) -> u32 {
        10 + (Rng(self.seed ^ 0x5EED_F00D).next_u64() % 20) as u32
    }

    pub fn life(&self) -> u32 {
        self.grow_ticks() + self.fade_ticks()
    }

    pub fn grown(&self, age: u32) -> f32 {
        let grow = self.grow_ticks();
        if grow == 0 {
            1.0
        } else {
            (age as f32 / grow as f32).min(1.0)
        }
    }

    pub fn alpha(&self, age: u32) -> f32 {
        let grow = self.grow_ticks();
        let life = self.life();
        if age >= life {
            0.0
        } else if age < grow {
            1.0
        } else {
            (life - age) as f32 / self.fade_ticks() as f32
        }
    }

    pub fn distance(&self, p: [f64; 3]) -> f64 {
        self.segments()
            .iter()
            .filter(|s| !s.branch)
            .map(|s| segment_distance(p, s.a, s.b))
            .fold(f64::INFINITY, f64::min)
    }
}
