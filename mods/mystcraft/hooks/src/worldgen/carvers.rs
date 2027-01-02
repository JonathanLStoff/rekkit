use crate::worldgen::terrain;
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use mod_api::*;

const TUNNEL_STEPS: u32 = 40;
const TUNNEL_RADIUS: i32 = 2;
const RAVINE_DEPTH: i32 = 24;
const RAVINE_LENGTH: i32 = 32;
const CHUNK_REACH: i32 = 8;
const CRUST: i32 = 4;

#[derive(Clone, Copy)]
struct Bounds {
    x: i32,
    z: i32,
    lo: i32,
    hi: i32,
    caps: [i32; 256],
}

impl Bounds {
    fn holds(self, p: [i32; 3]) -> bool {
        (self.x..self.x + 16).contains(&p[0])
            && (self.z..self.z + 16).contains(&p[2])
            && p[1] >= self.lo
            && p[1] <= self.caps[((p[0] - self.x) * 16 + p[2] - self.z) as usize]
    }

    fn reaches(self, center: [i32; 3], reach: i32) -> bool {
        center[0] + reach >= self.x
            && center[0] - reach < self.x + 16
            && center[2] + reach >= self.z
            && center[2] - reach < self.z + 16
            && center[1] + reach >= self.lo
            && center[1] - reach <= self.hi
    }
}

fn clear(chunk: &mut dyn ChunkAccess, bounds: Bounds, p: [i32; 3]) {
    if bounds.holds(p) {
        terrain::hollow(chunk, p);
    }
}

fn sphere(chunk: &mut dyn ChunkAccess, bounds: Bounds, center: [i32; 3], radius: i32) {
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dy * dy + dz * dz <= radius * radius {
                    let p = [center[0] + dx, center[1] + dy, center[2] + dz];
                    clear(chunk, bounds, p);
                }
            }
        }
    }
}

fn tunnels(
    chunk: &mut dyn ChunkAccess,
    bounds: Bounds,
    origin: [i32; 2],
    random: &mut dyn FnMut(u32) -> u32,
) {
    for _ in 0..random(4) {
        let mut at = [
            origin[0] + random(16) as i32,
            bounds.lo + random((bounds.hi - bounds.lo + 1) as u32) as i32,
            origin[1] + random(16) as i32,
        ];
        let mut dir = [1, 0, 0];
        for _ in 0..TUNNEL_STEPS {
            if random(3) == 0 {
                dir = [
                    random(3) as i32 - 1,
                    random(3) as i32 - 1,
                    random(3) as i32 - 1,
                ];
            }
            for axis in 0..3 {
                at[axis] += dir[axis];
            }
            at[1] = at[1].clamp(bounds.lo, bounds.hi);
            if bounds.reaches(at, TUNNEL_RADIUS) {
                sphere(chunk, bounds, at, TUNNEL_RADIUS);
            }
        }
    }
}

fn ravine(
    chunk: &mut dyn ChunkAccess,
    bounds: Bounds,
    origin: [i32; 2],
    random: &mut dyn FnMut(u32) -> u32,
) {
    if random(4) != 0 {
        return;
    }
    let x = origin[0] + random(16) as i32;
    let width = 1 + random(2) as i32;
    let floor = (bounds.hi - RAVINE_DEPTH).max(bounds.lo);
    let (z0, z1) = (origin[1], origin[1] + RAVINE_LENGTH);
    if x + width < bounds.x || x - width >= bounds.x + 16 || z1 <= bounds.z || z0 >= bounds.z + 16 {
        return;
    }
    for px in x - width..=x + width {
        for pz in z0..z1 {
            for py in floor..=bounds.hi {
                clear(chunk, bounds, [px, py, pz]);
            }
        }
    }
}

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess) {
    let caves = spec.features.contains(&Feature::Caves);
    let ravines = spec.features.contains(&Feature::Ravines);
    let lo = chunk.min_y() + 5;
    let pos = chunk.pos();
    let world = chunk.seed();
    let mut caps = [0; 256];
    for dx in 0..16 {
        for dz in 0..16 {
            let floor = terrain::column_floor(spec, world, pos.x * 16 + dx, pos.z * 16 + dz);
            caps[(dx * 16 + dz) as usize] = floor - CRUST;
        }
    }
    let hi = caps.iter().copied().max().unwrap_or(lo);
    if (!caves && !ravines) || hi < lo {
        return;
    }
    let bounds = Bounds {
        x: pos.x * 16,
        z: pos.z * 16,
        lo,
        hi,
        caps,
    };
    for ox in pos.x - CHUNK_REACH..=pos.x + CHUNK_REACH {
        for oz in pos.z - CHUNK_REACH..=pos.z + CHUNK_REACH {
            let mut state = terrain::chunk_state(world, spec.seed, ox, oz);
            let mut random = |n: u32| terrain::roll(&mut state, n);
            let origin = [ox * 16, oz * 16];
            if caves {
                tunnels(chunk, bounds, origin, &mut random);
            }
            if ravines {
                ravine(chunk, bounds, origin, &mut random);
            }
        }
    }
}
