use mod_api::*;
use std::sync::OnceLock;

const PICTURE: &str = "tubestuff:block/black_hole";
const RANGE: f64 = 24.0;
const PLANE: f32 = 0.001;
const BIG: f32 = 14.0 / 16.0;
const SMALL: f32 = 8.0 / 16.0;
const BIG_RATE: f64 = 33.3;
const SMALL_RATE: f64 = 100.0;
const SPAWN: f64 = 1.2;
const DRIFT: f64 = 0.04;
const FACES: [(usize, bool); 6] = [
    (0, false),
    (0, true),
    (1, false),
    (1, true),
    (2, false),
    (2, true),
];

static DARK: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    DARK.get_or_init(|| r.particle_key("minecraft:squid_ink"));
}

pub fn submit(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    if !crate::options::animation() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let centre = event.pos.map(|v| f64::from(v) + 0.5);
    let near: f64 = (0..3)
        .map(|i| (camera.position[i] - centre[i]).powi(2))
        .sum();
    if near > RANGE * RANGE {
        return;
    }
    let t = event.draw.animation_time();
    let big = (t * BIG_RATE).rem_euclid(360.0) as f32;
    let small = (-t * SMALL_RATE).rem_euclid(360.0) as f32;
    for (axis, high) in FACES {
        let mut normal = [0.0; 3];
        normal[axis] = 1.0;
        for (size, angle) in [(BIG, big), (SMALL, small)] {
            event.draw.push();
            event.draw.rotate_about(normal, angle, [0.5; 3]);
            event.draw.quad(
                PICTURE,
                face(axis, high, size),
                [0.0, 0.0, 16.0, 16.0],
                0xFFFFFF,
            );
            event.draw.pop();
        }
    }
}

fn face(axis: usize, high: bool, size: f32) -> [[f32; 3]; 4] {
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let plane = if high { 1.0 + PLANE } else { -PLANE };
    let half = size / 2.0;
    [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)].map(|(su, sv)| {
        let mut corner = [0.5; 3];
        corner[axis] = plane;
        corner[u] = 0.5 + su * half;
        corner[v] = 0.5 + sv * half;
        corner
    })
}

pub fn client_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    if event.state.block().id(host) != "tubestuff:black_hole_chest" || !crate::options::particles()
    {
        return;
    }
    let Some(&key) = DARK.get() else {
        return;
    };
    let centre = event.pos.map(f64::from).map(|v| v + 0.5);
    for _ in 0..2 {
        let raw = [0; 3].map(|_| event.random.next_double() * 2.0 - 1.0);
        let len = raw.iter().map(|c| c * c).sum::<f64>().sqrt();
        if len < 1e-6 {
            continue;
        }
        let dir = raw.map(|c| c / len);
        let at = [0, 1, 2].map(|i| centre[i] + dir[i] * SPAWN);
        let velocity = dir.map(|c| -c * DRIFT);
        host.add_particle(&ParticleOptions::simple(key), at, velocity);
    }
}
