use super::random::mix;

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[derive(Clone, Copy, Debug)]
pub struct Noise {
    seed: u64,
    octaves: u32,
    scale_xz: f64,
    scale_y: f64,
}

impl Noise {
    pub fn new(seed: u64, octaves: u32, scale_xz: f64, scale_y: f64) -> Self {
        Self {
            seed,
            octaves,
            scale_xz,
            scale_y,
        }
    }

    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        let (mut fx, mut fy, mut fz) = (x / self.scale_xz, y / self.scale_y, z / self.scale_xz);
        let (mut total, mut weight, mut amp) = (0.0, 0.0, 1.0);
        for octave in 0..self.octaves {
            let salt = self.seed ^ mix(u64::from(octave) + 1);
            total += amp * value(salt, fx, fy, fz);
            weight += amp;
            amp *= 0.5;
            fx *= 2.0;
            fy *= 2.0;
            fz *= 2.0;
        }
        if weight > 0.0 {
            total / weight
        } else {
            0.0
        }
    }
}

pub struct Noises {
    pub first: Noise,
    pub second: Noise,
    pub selector: Noise,
    pub offset: Noise,
    pub surface: Noise,
}

impl Noises {
    pub fn new(seed: i64) -> Self {
        let s = mix(seed as u64);
        Self {
            first: Noise::new(s ^ 0x11, 16, 684.412, 684.412),
            second: Noise::new(s ^ 0x22, 16, 684.412, 684.412),
            selector: Noise::new(s ^ 0x33, 8, 684.412 / 80.0, 684.412 / 160.0),
            offset: Noise::new(s ^ 0x44, 16, 200.0, 200.0),
            surface: Noise::new(s ^ 0x55, 4, 16.0, 16.0),
        }
    }
}

fn value(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let (x0, y0, z0) = (x.floor(), y.floor(), z.floor());
    let (fx, fy, fz) = (fade(x - x0), fade(y - y0), fade(z - z0));
    let (ix, iy, iz) = (x0 as i64, y0 as i64, z0 as i64);
    let corner = |dx: i64, dy: i64, dz: i64| lattice(seed, ix + dx, iy + dy, iz + dz);
    let edge = |dy: i64, dz: i64| lerp(corner(0, dy, dz), corner(1, dy, dz), fx);
    let plane = |dz: i64| lerp(edge(0, dz), edge(1, dz), fy);
    lerp(plane(0), plane(1), fz)
}

fn lattice(seed: u64, x: i64, y: i64, z: i64) -> f64 {
    let h = mix(seed ^ mix(x as u64 ^ mix(y as u64 ^ mix(z as u64))));
    (h >> 11) as f64 / 4_503_599_627_370_496.0 - 1.0
}

fn fade(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
