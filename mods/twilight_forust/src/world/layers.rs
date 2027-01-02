use super::random::LayerRng;
use super::Biome;

pub type Map<'a> = &'a dyn Fn(Rect) -> Vec<i32>;

const LAKE: i32 = Biome::Lake.id();
const TWILIGHT: i32 = Biome::TwilightForest.id();
const DENSE: i32 = Biome::DenseForest.id();
const HIGHLANDS: i32 = Biome::Highlands.id();
const MUSHROOMS: i32 = Biome::Mushrooms.id();
const SWAMP: i32 = Biome::Swamp.id();
const STREAM: i32 = Biome::Stream.id();
const SNOW: i32 = Biome::Snow.id();
const GLACIER: i32 = Biome::Glacier.id();
const CLEARING: i32 = Biome::Clearing.id();
const CLEARING_BORDER: i32 = Biome::ClearingBorder.id();
const LAKE_BORDER: i32 = Biome::LakeBorder.id();
const DEEP_MUSHROOMS: i32 = Biome::DeepMushrooms.id();
const MAJOR: i32 = Biome::MajorFeature.id();
const MINOR: i32 = Biome::MinorFeature.id();
const DARK: i32 = Biome::DarkForest.id();
const ENCHANTED: i32 = Biome::EnchantedForest.id();
const FIRE_SWAMP: i32 = Biome::FireSwamp.id();

const COMMON: [i32; 7] = [TWILIGHT, DENSE, HIGHLANDS, MUSHROOMS, SWAMP, CLEARING, DARK];
const RARE: [i32; 5] = [LAKE, GLACIER, DEEP_MUSHROOMS, ENCHANTED, FIRE_SWAMP];
const NEIGHBOURS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const ROOT_SALT: u64 = 1;
const MINOR_SALT: u64 = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub z: i32,
    pub w: usize,
    pub h: usize,
}

impl Rect {
    fn grow(self, pad: i32) -> Rect {
        let extra = (2 * pad) as usize;
        Rect {
            x: self.x - pad,
            z: self.z - pad,
            w: self.w + extra,
            h: self.h + extra,
        }
    }

    fn halved(self, extra: usize) -> Rect {
        let x = self.x >> 1;
        let z = self.z >> 1;
        let last_x = (self.x + self.w as i32 - 1) >> 1;
        let last_z = (self.z + self.h as i32 - 1) >> 1;
        Rect {
            x,
            z,
            w: (last_x - x) as usize + extra,
            h: (last_z - z) as usize + extra,
        }
    }

    fn cells(self, f: impl Fn(i32, i32) -> i32) -> Vec<i32> {
        let mut out = Vec::with_capacity(self.w * self.h);
        for j in 0..self.h {
            for i in 0..self.w {
                out.push(f(self.x + i as i32, self.z + j as i32));
            }
        }
        out
    }

    fn get(self, values: &[i32], x: i32, z: i32) -> i32 {
        match (usize::try_from(x - self.x), usize::try_from(z - self.z)) {
            (Ok(i), Ok(j)) if i < self.w && j < self.h => {
                values.get(j * self.w + i).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }
}

pub fn final_map(seed: i64, r: Rect) -> Vec<i32> {
    let root = |q: Rect| root_biomes(seed, q);
    let fuzzy = |q: Rect| zoom(&root, LayerRng::new(seed, 1000), q);
    let wide = |q: Rect| zoom(&fuzzy, LayerRng::new(seed, 1001), q);
    let bordered = |q: Rect| border(&wide, q);
    let coarse = |q: Rect| zoom(&bordered, LayerRng::new(seed, 1002), q);
    let sixteen = |q: Rect| zoom(&coarse, LayerRng::new(seed, 1003), q);
    let minor = |q: Rect| minors(&sixteen, LayerRng::new(seed, MINOR_SALT), q);
    let no_major = |q: Rect| clear_major(&sixteen, q);
    let no_minor = |q: Rect| clear_minor(&no_major, &minor, q);
    let mid = |q: Rect| zoom(&no_minor, LayerRng::new(seed, 1004), q);
    let biome64 = |q: Rect| zoom(&mid, LayerRng::new(seed, 1005), q);
    let stream = |q: Rect| streams(&biome64, q);
    let base = |q: Rect| overlay(&stream, &biome64, q);
    let half = |q: Rect| sparse(&minor, q);
    let features = |q: Rect| sparse(&half, q);
    reinsert(&features, &base, r)
}

fn root_biomes(seed: i64, r: Rect) -> Vec<i32> {
    let rng = LayerRng::new(seed, ROOT_SALT);
    r.cells(|x, z| {
        let roll = rng.at(x, z);
        let pick = (roll >> 8) as usize;
        if roll.is_multiple_of(15) {
            RARE[pick % RARE.len()]
        } else {
            COMMON[pick % COMMON.len()]
        }
    })
}

fn zoom(src: Map, rng: LayerRng, r: Rect) -> Vec<i32> {
    let pr = r.halved(2);
    let parent = src(pr);
    r.cells(|x, z| {
        let (px, pz) = (x >> 1, z >> 1);
        let a = pr.get(&parent, px, pz);
        let b = pr.get(&parent, px + 1, pz);
        let c = pr.get(&parent, px, pz + 1);
        let d = pr.get(&parent, px + 1, pz + 1);
        match (x & 1, z & 1) {
            (0, 0) => a,
            (1, 0) => pick_pair(&rng, x, z, a, b),
            (0, 1) => pick_pair(&rng, x, z, a, c),
            _ => pick_four(&rng, x, z, [a, b, c, d]),
        }
    })
}

fn pick_pair(rng: &LayerRng, x: i32, z: i32, a: i32, b: i32) -> i32 {
    if a == b || rng.below(x, z, 2) == 0 {
        a
    } else {
        b
    }
}

fn pick_four(rng: &LayerRng, x: i32, z: i32, values: [i32; 4]) -> i32 {
    for candidate in values {
        if values.iter().filter(|&&v| v == candidate).count() >= 2 {
            return candidate;
        }
    }
    values[rng.below(x, z, 4) as usize]
}

fn sparse(src: Map, r: Rect) -> Vec<i32> {
    let pr = r.halved(1);
    let parent = src(pr);
    r.cells(|x, z| {
        if (x & 1) == 0 && (z & 1) == 0 {
            pr.get(&parent, x >> 1, z >> 1)
        } else {
            0
        }
    })
}

fn border(src: Map, r: Rect) -> Vec<i32> {
    let p = r.grow(1);
    let parent = src(p);
    r.cells(|x, z| {
        let centre = p.get(&parent, x, z);
        let around = NEIGHBOURS.map(|(dx, dz)| p.get(&parent, x + dx, z + dz));
        border_id(centre, &around)
    })
}

fn border_id(centre: i32, around: &[i32; 4]) -> i32 {
    let touches = |other: i32| around.iter().any(|&v| v != other);
    match centre {
        LAKE if touches(LAKE) => LAKE_BORDER,
        CLEARING if touches(CLEARING) => CLEARING_BORDER,
        DEEP_MUSHROOMS if touches(DEEP_MUSHROOMS) => MUSHROOMS,
        GLACIER if touches(GLACIER) => SNOW,
        _ => centre,
    }
}

fn major_at(x: i32, z: i32) -> bool {
    (x & 15) == 0 && (z & 15) == 0
}

fn has_multiple(lo: i32, hi: i32) -> bool {
    (lo + 15).div_euclid(16) * 16 <= hi
}

fn major_near(x: i32, z: i32, reach: i32) -> bool {
    has_multiple(x - reach, x + reach) && has_multiple(z - reach, z + reach)
}

fn is_normal(biome: i32) -> bool {
    biome > 0 && biome < MAJOR
}

fn minors(biome: Map, rng: LayerRng, r: Rect) -> Vec<i32> {
    let p = r.grow(1);
    let around = biome(p);
    r.cells(|x, z| {
        if major_at(x, z) {
            return MAJOR;
        }
        let centre = p.get(&around, x, z);
        let uniform =
            (-1..=1).all(|dz| (-1..=1).all(|dx| p.get(&around, x + dx, z + dz) == centre));
        if uniform && rng.below(x, z, 256) == 0 {
            MINOR
        } else {
            0
        }
    })
}

fn clear_major(biome: Map, r: Rect) -> Vec<i32> {
    let values = biome(r);
    r.cells(|x, z| {
        let centre = r.get(&values, x, z);
        if is_normal(centre) && major_near(x, z, 2) {
            0
        } else {
            centre
        }
    })
}

fn clear_minor(biome: Map, minor_map: Map, r: Rect) -> Vec<i32> {
    let values = biome(r);
    let g = r.grow(3);
    let minors = minor_map(g);
    r.cells(|x, z| {
        let centre = r.get(&values, x, z);
        let near = (-3..=3).any(|dz| (-3..=3).any(|dx| g.get(&minors, x + dx, z + dz) == MINOR));
        if is_normal(centre) && near {
            0
        } else {
            centre
        }
    })
}

fn streams(biome: Map, r: Rect) -> Vec<i32> {
    let p = r.grow(1);
    let values = biome(p);
    r.cells(|x, z| {
        let centre = p.get(&values, x, z);
        let cut = NEIGHBOURS
            .iter()
            .any(|&(dx, dz)| !exempt(centre, p.get(&values, x + dx, z + dz)));
        if cut {
            STREAM
        } else {
            -1
        }
    })
}

fn exempt(a: i32, b: i32) -> bool {
    a == b
        || a == 0
        || b == 0
        || a == LAKE
        || b == LAKE
        || a == CLEARING
        || b == CLEARING
        || is_pair(a, b, GLACIER, SNOW)
        || is_pair(a, b, DEEP_MUSHROOMS, MUSHROOMS)
        || is_pair(a, b, SWAMP, FIRE_SWAMP)
}

fn is_pair(a: i32, b: i32, p: i32, q: i32) -> bool {
    (a == p && b == q) || (a == q && b == p)
}

fn overlay(top: Map, base: Map, r: Rect) -> Vec<i32> {
    top(r)
        .into_iter()
        .zip(base(r))
        .map(|(t, b)| if t >= 0 { t } else { b })
        .collect()
}

fn reinsert(features: Map, base: Map, r: Rect) -> Vec<i32> {
    features(r)
        .into_iter()
        .zip(base(r))
        .map(|(f, b)| {
            if f > 0 {
                f
            } else if b <= 0 {
                TWILIGHT
            } else {
                b
            }
        })
        .collect()
}
