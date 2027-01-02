use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rekkit_hooks::page::Page;

const QUIET: Duration = Duration::from_millis(3000);
const FORCED: Duration = Duration::from_millis(8000);
const SHOWN: Duration = Duration::from_millis(300);
const IDLE: Duration = Duration::from_millis(200);
const ODDS: u32 = 3000;
const BOLT: u32 = 0xFFFF_3333;
const CORE: u32 = 0xFFFF_FFFF;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn gauss(&mut self, spread: f32) -> f32 {
        (self.unit() + self.unit() + self.unit() - 1.5) * 2.0 * spread
    }
}

struct Fx {
    rng: Rng,
    last: Instant,
    seen: Option<Instant>,
    shown: Option<Instant>,
    bolts: Vec<Vec<[f32; 2]>>,
}

impl Fx {
    fn new(now: Instant) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        Self {
            rng: Rng(nanos),
            last: now,
            seen: None,
            shown: None,
            bolts: Vec::new(),
        }
    }
}

static FX: Mutex<Option<Fx>> = Mutex::new(None);

pub fn draw(page: &mut Page, rect: [f32; 4], disarm: bool) {
    let mut slot = FX.lock().unwrap_or_else(|poison| poison.into_inner());
    if !disarm {
        *slot = None;
        return;
    }
    let now = Instant::now();
    let fx = slot.get_or_insert_with(|| Fx::new(now));
    if fx.seen.is_none_or(|seen| now.duration_since(seen) > IDLE) {
        fx.last = now;
        fx.shown = None;
    }
    fx.seen = Some(now);
    let delta = now.duration_since(fx.last);
    if (delta > QUIET && fx.rng.below(ODDS) == 0) || delta > FORCED {
        let seed = fx.rng.next();
        fx.bolts = strike(seed, rect);
        fx.last = now;
        fx.shown = Some(now);
    }
    let Some(shown) = fx.shown else { return };
    if now.duration_since(shown) > SHOWN {
        fx.shown = None;
        return;
    }
    for bolt in &fx.bolts {
        draw_bolt(page, rect, bolt);
    }
}

fn strike(seed: u64, rect: [f32; 4]) -> Vec<Vec<[f32; 2]>> {
    let mut rng = Rng(seed);
    let [x, y, w, h] = rect;
    let centre = [
        x + w / 4.0 + rng.below((w / 2.0) as u32) as f32,
        y + h / 4.0 + rng.below((h / 2.0) as u32) as f32,
    ];
    let offset = rng.below(4);
    let count = 3 + rng.below(6);
    (0..count)
        .map(|i| {
            let end = edge((i + offset) % 4, rect, &mut rng);
            branch(&mut rng, centre, end)
        })
        .collect()
}

fn edge(side: u32, rect: [f32; 4], rng: &mut Rng) -> [f32; 2] {
    let [x, y, w, h] = rect;
    match side {
        0 => [x, y + rng.below(h as u32) as f32],
        1 => [x + rng.below(w as u32) as f32, y],
        2 => [x + w, y + rng.below(h as u32) as f32],
        _ => [x + rng.below(w as u32) as f32, y + h],
    }
}

fn branch(rng: &mut Rng, from: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    let start = [from[0] + rng.gauss(2.0), from[1] + rng.gauss(2.0)];
    let end = [to[0] + rng.gauss(3.0), to[1] + rng.gauss(3.0)];
    let steps = rng.below(50);
    let mut points = vec![start];
    for i in 1..steps {
        let t = i as f32 / steps as f32;
        points.push([
            start[0] + (end[0] - start[0]) * t + rng.gauss(2.0),
            start[1] + (end[1] - start[1]) * t + rng.gauss(2.0),
        ]);
    }
    points.push(end);
    points
}

fn draw_bolt(page: &mut Page, rect: [f32; 4], bolt: &[[f32; 2]]) {
    let [x, y, w, h] = rect;
    for pair in bolt.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let len = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
        let steps = ((len / 2.0).ceil() as u32).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let px = (a[0] + (b[0] - a[0]) * t).clamp(x, x + w - 3.0);
            let py = (a[1] + (b[1] - a[1]) * t).clamp(y, y + h - 3.0);
            page.fill([px, py, 3.0, 3.0], BOLT);
            page.fill([px + 1.0, py + 1.0, 1.0, 1.0], CORE);
        }
    }
}
