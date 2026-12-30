//! How the crystal clusters, the crystal core, its beams to the node, and the crystals in a capacitor look at a
//! moment (`TileCrystalRenderer`, `TileCrystalCoreRenderer`, `TileCrystalCapacitorRenderer`, `FXBeam`).

use crate::crystal_capacitor::green;
use crate::crystal_core::{Spin, centre};
use rekkit_core::side::Direction;

/// The game's own random numbers, seeded with [`seed`]: the same block always looks the same.
pub trait Draws {
    /// From 0 to below `bound`.
    fn int(&mut self, bound: i32) -> i32;
    /// From 0 to below 1.
    fn float(&mut self) -> f32;
}

pub fn seed([x, y, z]: [i32; 3]) -> i64 {
    i64::from(x.wrapping_add(y.wrapping_mul(z)))
}

/// The light on a crystal that flickers with `shade`, up to 1: block light alone, as the engine packs it.
fn light(shade: f32) -> u32 {
    ((210.0 * shade) as u32) << 8
}

/// A colour as the original draws it: each channel over 220, cut at 1.
fn tint(color: u32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |all, shift| {
        let channel = (color >> shift & 0xFF) as f32;
        all << 8 | (channel * 255.0 / 220.0).round().min(255.0) as u32
    })
}

/// How bright a crystal of a cluster or of the core is now.
fn flicker(tick: i32, random: &mut impl Draws) -> u32 {
    let beat = (tick + random.int(10)) as f32 / (5.0 + random.float());
    light(beat.sin() * 0.075 + 0.925)
}

/// How wide, long and deep a crystal is, `size` times the usual.
fn crystal_scale(size: f32, random: &mut impl Draws) -> [f32; 3] {
    [(0.15, 0.075), (0.5, 0.1), (0.15, 0.05)]
        .map(|(least, more)| (least + random.float() * more) * size)
}

// The clusters.

/// A big crystal and four small ones around it.
pub const CLUSTER_CRYSTALS: usize = 5;

/// One crystal of a cluster, from the place and turn of [`cluster_pose`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterCrystal {
    pub tint: u32,
    pub light: u32,
    /// Degrees about y, then x.
    pub turns: [f32; 2],
    pub scale: [f32; 3],
}

/// The seed of the cluster at `pos`, by its place in [`crate::crystal_cluster::BLOCKS`].
pub fn cluster_seed([x, y, z]: [i32; 3], cluster: usize) -> i64 {
    seed([x.wrapping_add(cluster as i32), y, z])
}

/// The crystals of a cluster, by its place in [`crate::crystal_cluster::BLOCKS`]. The mixed one, the last, is a
/// vis crystal with one of each of the others.
pub fn cluster_crystals(
    cluster: usize,
    tick: i32,
    random: &mut impl Draws,
) -> [ClusterCrystal; CLUSTER_CRYSTALS] {
    let own = CORE_COLORS.get(cluster).copied();
    std::array::from_fn(|i| {
        let (color, turns, size) = if i == 0 {
            let mut lean = || (random.float() - random.float()) * 5.0;
            (CORE_COLORS[4], [lean(), lean()], 1.1)
        } else {
            let around = random.int(45) + 90 * i as i32;
            let lean = 15 + random.int(15);
            (CORE_COLORS[i - 1], [around as f32, lean as f32], 0.8)
        };
        ClusterCrystal {
            tint: tint(own.unwrap_or(color)),
            turns,
            light: flicker(tick, random),
            scale: crystal_scale(size, random),
        }
    })
}

/// Where in its block a cluster that points to `facing` starts, and the axis (0 to 2) and degrees that turn its
/// up to there.
pub fn cluster_pose(facing: Direction) -> ([f32; 3], usize, f32) {
    let (axis, degrees) = match facing {
        Direction::Down => (0, 180.0),
        Direction::Up => (0, 0.0),
        Direction::North => (0, -90.0),
        Direction::South => (0, 90.0),
        Direction::West => (2, 90.0),
        Direction::East => (2, -90.0),
    };
    let start = facing.offset().map(|step| 0.5 - 0.8 * step as f32);
    (start, axis, degrees)
}

// The core.

pub const CORE_CRYSTALS: usize = 20;
const CORE_SIZE: f32 = 0.7;
/// `BlockCustomOreItem.colors` 1 to 5: air, fire, water, earth, vis.
const CORE_COLORS: [u32; 5] = [0xFF_FF7E, 0xFF_3C01, 0x00_90FF, 0x00_A000, 0xAA_32FC];

/// One crystal of the core. From the middle of the core, [`core_height`] up, it is turned by `turns`, moved
/// `along` its new y axis and scaled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoreCrystal {
    pub tint: u32,
    pub light: u32,
    /// Degrees about z, then y, then x.
    pub turns: [f32; 3],
    pub along: f32,
    pub scale: [f32; 3],
}

/// The middle of the core above its block's lower side.
pub fn core_height(spin: &Spin) -> f32 {
    0.5 + spin.core.speed
}

pub fn core_crystals(
    spin: &Spin,
    partial: f32,
    tick: i32,
    random: &mut impl Draws,
) -> [CoreCrystal; CORE_CRYSTALS] {
    let speed = spin.core.speed;
    let ahead = if spin.core.active {
        partial * speed
    } else {
        0.0
    };
    let turned = spin.rotation + ahead;
    let mut color = 0;
    std::array::from_fn(|i| {
        // One further each time, and two at each fifth.
        color += if i % 5 == 0 { 2 } else { 1 };
        if color > CORE_COLORS.len() {
            color = 1;
        }
        CoreCrystal {
            tint: tint(CORE_COLORS[color - 1]),
            light: flicker(tick, random),
            turns: [
                turned * 2.0,
                turned + 18.0 * i as f32,
                30.0 * (1 + i % 5) as f32,
            ],
            along: -0.1 + speed / 4.0,
            scale: crystal_scale(CORE_SIZE, random),
        }
    })
}

/// On fancy graphics; the engine has no fast ones.
pub const RAYS: usize = 20;
/// The seed of the rays of every core.
pub const RAY_SEED: i64 = 245;
/// From the root to the end of a ray, whose alpha goes from 1 to 0.
pub const RAY_COLORS: [[u8; 3]; 2] = [[0xFF; 3], [0xFF, 0xCC, 0xFF]];

/// A ray of light from the middle of the core: three sides that meet there and end between `ends`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Degrees about x, y, z, x, y and z. Each ray starts from where the last one was turned to.
    pub turns: [f32; 6],
    pub ends: [[f32; 3]; 3],
}

pub fn rays(tick: i32, random: &mut impl Draws) -> [Ray; RAYS] {
    let grown = tick.clamp(0, 10) as f32 / 10.0 / 30.0;
    std::array::from_fn(|_| {
        let mut turns = [(); 6].map(|()| random.float() * 360.0);
        turns[5] += tick as f32 / 500.0 * 360.0;
        let long = (random.float() * 20.0 + 5.0) * grown;
        let wide = (random.float() * 2.0 + 1.0) * grown;
        let ends = [
            [-0.866 * wide, long, -0.5 * wide],
            [0.866 * wide, long, -0.5 * wide],
            [0.0, long, wide],
        ];
        Ray { turns, ends }
    })
}

// The capacitor.

pub const CUBE_SIZE: f32 = 0.3;

/// One of the eight cubes in a capacitor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cube {
    /// Its lower north-west corner in the block.
    pub corner: [f32; 3],
    pub light: u32,
}

pub fn capacitor_cubes(pos: [i32; 3], tick: i32, random: &mut impl Draws) -> [Cube; 8] {
    let [x, y, z] = pos.map(|at| at as f32);
    let sway = |slower: usize, place: f32| (tick as f32 / (10.0 + slower as f32 + place)).sin();
    std::array::from_fn(|i| {
        let (xx, zz, yy) = (i >> 2, i >> 1 & 1, i & 1);
        let sways = [
            sway(xx * yy, x % 8.0),
            sway(zz * xx, z % 4.0),
            sway(yy * zz, y % 6.0),
        ];
        let cell = [xx, yy, zz].map(|cell| cell as f32 * 0.4 - 0.2 + (1.0 - CUBE_SIZE) / 2.0);
        let beat = (tick + random.int(10)) as f32 / (10.0 + random.float());
        Cube {
            corner: std::array::from_fn(|axis| cell[axis] + sways[axis] * 0.02),
            light: light(beat.sin() * 0.05 + 0.95),
        }
    })
}

/// White when empty, magenta when full.
pub fn capacitor_tint(stored: i16) -> u32 {
    let green = (green(stored).clamp(0.0, 1.0) * 255.0).round() as u32;
    tint(0xFF_00FF | green << 8)
}

// The beams.

/// A core sends new beams once in this many ticks, and they last as long.
const BEAM_TICKS: i32 = 20;
/// How far from the core beams are seen, on fancy graphics.
pub const BEAM_SIGHT: f64 = 50.0;
/// White, alpha 0.4.
pub const BEAM_COLOR: u32 = 0x66FF_FFFF;
/// Half the width of a beam at the core, in blocks.
const BEAM_HALF: f64 = 0.15;

/// The two beams from a core to its node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    core: [i32; 3],
    pub from: [f64; 3],
    pub to: [f64; 3],
    /// How many times wider they are at the node: for the first beam, and for the second.
    pub ends: [f64; 2],
    age: i32,
}

/// The beams a client shows.
#[derive(Debug, Default)]
pub struct Beams(Vec<Beam>);

impl Beams {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &Beam> {
        self.0.iter()
    }

    /// One tick. `cores` are the working ones; `node` gives where a node is drawn, and its level.
    pub fn tick(
        &mut self,
        cores: &[([i32; 3], Spin)],
        mut node: impl FnMut(u32) -> Option<([f32; 3], i16)>,
    ) {
        self.0.retain_mut(|beam| {
            beam.age += 1;
            beam.age <= BEAM_TICKS
        });
        for (core, spin) in cores {
            if spin.count % BEAM_TICKS != 0 {
                continue;
            }
            let Some((to, level)) = spin.core.node.and_then(&mut node) else {
                continue;
            };
            let mut from = centre(*core);
            from[1] += f64::from(spin.core.speed);
            let end = f64::from(level) / 100.0;
            self.0.retain(|beam| beam.core != *core);
            self.0.push(Beam {
                core: *core,
                from,
                to: to.map(f64::from),
                ends: [end, end / 2.0],
                age: 0,
            });
        }
    }
}

/// A side of a beam: its corners in the world and their places on the beam's sheet, which repeats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blade {
    pub corners: [[f64; 3]; 4],
    pub uv: [[f32; 2]; 4],
}

/// The three crossed blades of a beam, `end` times wider at `to`. `time` is the game time in ticks with the part
/// of a tick: they turn 5 degrees a tick, and their light runs from the node to the core.
pub fn beam_blades(from: [f64; 3], to: [f64; 3], end: f64, time: f64) -> [Blade; 3] {
    let spin = time.rem_euclid(72.0) * 5.0;
    let slide = (time * 0.2).rem_euclid(1.0);
    blades(from, to, [BEAM_HALF, BEAM_HALF * end], spin, slide)
}

/// The blades of any beam: half their width at `from` and at `to`, the degrees they have turned by, and how far
/// their light has run, in sheets.
pub fn blades(
    from: [f64; 3],
    to: [f64; 3],
    [half, wide]: [f64; 2],
    spin: f64,
    slide: f64,
) -> [Blade; 3] {
    let [x, y, z] = std::array::from_fn(|i| from[i] - to[i]);
    let flat = x.hypot(z);
    let length = flat.hypot(y);
    let yaw = x.atan2(z).to_degrees();
    let pitch = y.atan2(flat).to_degrees();

    std::array::from_fn(|i| {
        let turn = spin + 60.0 * (i + 1) as f64;
        let place = |aside: f64, along: f64| {
            let at = rotate(1, turn, [aside, along, 0.0]);
            let at = rotate(0, pitch, at);
            let at = rotate(2, -180.0 - yaw, at);
            let at = rotate(0, 90.0, at);
            std::array::from_fn(|i| from[i] + at[i])
        };
        let v = slide - 1.0 + i as f64 / 3.0;
        let (near, far) = (v as f32, (v + length) as f32);
        Blade {
            corners: [
                place(-wide, length),
                place(-half, 0.0),
                place(half, 0.0),
                place(wide, length),
            ],
            uv: [[1.0, far], [1.0, near], [0.0, near], [0.0, far]],
        }
    })
}

/// Turns a point counterclockwise about axis 0 to 2, seen from its positive end.
fn rotate(axis: usize, degrees: f64, at: [f64; 3]) -> [f64; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut out = at;
    out[a] = at[a] * cos - at[b] * sin;
    out[b] = at[a] * sin + at[b] * cos;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crystal_core::Core;

    /// Always the same draw.
    struct Fixed(f32);

    impl Draws for Fixed {
        fn int(&mut self, bound: i32) -> i32 {
            (self.0 * bound as f32) as i32
        }
        fn float(&mut self) -> f32 {
            self.0
        }
    }

    fn spin(active: bool, speed: f32, count: i32) -> Spin {
        Spin {
            core: Core {
                active,
                speed,
                node: Some(3),
            },
            count,
            rotation: 40.0,
        }
    }

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    }

    fn middle(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| (a[i] + b[i]) / 2.0)
    }

    #[test]
    fn the_seed_wraps_as_the_original_does() {
        assert_eq!(seed([4, 60, -9]), -536);
        assert_eq!(seed([0, 65_536, 65_536]), 0);
    }

    #[test]
    fn a_cluster_is_a_big_crystal_with_four_leaning_ones_around_it() {
        for draw in [0.0, 0.5, 0.999] {
            let [big, small @ ..] = cluster_crystals(0, 0, &mut Fixed(draw));
            assert_eq!(big.turns, [0.0; 2], "both draws are the same here");
            assert!((big.scale[1] - (0.5 + draw * 0.1) * 1.1).abs() < 1e-6);
            for (i, crystal) in small.iter().enumerate() {
                let [around, lean] = crystal.turns;
                let quarter = 90.0 * (i + 1) as f32;
                assert!((quarter..quarter + 45.0).contains(&around));
                assert!((15.0..30.0).contains(&lean));
                assert!((crystal.scale[0] - (0.15 + draw * 0.075) * 0.8).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn a_cluster_has_the_tints_of_its_item() {
        for (cluster, block) in crate::crystal_cluster::BLOCKS.iter().enumerate() {
            let mut all = crate::block_tints::FIXED.iter();
            let item = all.find(|(name, _)| name == block).unwrap().1;
            let drawn = cluster_crystals(cluster, 0, &mut Fixed(0.0));
            assert_eq!(drawn.map(|c| 0xFF00_0000 | c.tint), item, "{block}");
        }
    }

    #[test]
    fn a_cluster_stands_on_the_block_it_hangs_on() {
        for facing in Direction::ALL {
            let (start, axis, degrees) = cluster_pose(facing);
            let step = facing.offset().map(f64::from);
            let up = rotate(axis, f64::from(degrees), [0.0, 1.0, 0.0]);
            assert!(near(up, step), "{facing:?}");
            let behind = step.map(|step| 0.5 - step * 0.8);
            assert!(near(start.map(f64::from), behind), "{facing:?}");
        }
    }

    #[test]
    fn the_kind_of_a_cluster_counts_in_its_seed() {
        assert_eq!(cluster_seed([4, 60, -9], 0), seed([4, 60, -9]));
        assert_eq!(cluster_seed([4, 60, -9], 5), -531);
    }

    #[test]
    fn the_crystals_of_a_core_lean_30_to_150_and_stand_18_degrees_apart() {
        let crystals = core_crystals(&Spin::default(), 0.5, 0, &mut Fixed(0.0));
        for (i, crystal) in crystals.iter().enumerate() {
            assert_eq!(crystal.turns[0], 0.0);
            assert_eq!(crystal.turns[1], 18.0 * i as f32);
            assert_eq!(crystal.turns[2], [30.0, 60.0, 90.0, 120.0, 150.0][i % 5]);
            assert_eq!(crystal.along, -0.1);
            assert_eq!(crystal.scale, [0.15 * 0.7, 0.5 * 0.7, 0.15 * 0.7]);
        }
    }

    #[test]
    fn their_colours_go_round_and_skip_one_at_each_fifth() {
        let tints = core_crystals(&Spin::default(), 0.0, 0, &mut Fixed(0.0)).map(|c| c.tint);
        let [air, fire, water, earth, vis] = CORE_COLORS.map(tint);
        assert_eq!(tints[..5], [fire, water, earth, vis, air]);
        assert_eq!(tints[5..10], [water, earth, vis, air, fire]);
        assert_eq!(tints[10..15], [earth, vis, air, fire, water]);
        assert_eq!(tints[15..], [vis, air, fire, water, earth]);
    }

    #[test]
    fn the_core_has_the_colours_of_the_crystal_clusters() {
        let of_blocks = CORE_COLORS.map(|color| 0xFF00_0000 | tint(color));
        let clusters = ["air", "fire", "water", "earth", "vis"].map(|name| {
            let name = format!("thaumrust_3:{name}_crystal_cluster");
            let mut all = crate::block_tints::FIXED.iter();
            all.find(|(block, _)| *block == name).unwrap().1[0]
        });
        assert_eq!(of_blocks, clusters);
    }

    #[test]
    fn a_core_rises_and_turns_with_its_speed() {
        let fast = spin(true, 1.0, 0);
        assert_eq!(core_height(&fast), 1.5);
        assert_eq!(core_height(&Spin::default()), 0.5);
        let first = core_crystals(&fast, 0.5, 0, &mut Fixed(0.0))[0];
        assert_eq!(first.turns[..2], [81.0, 40.5]);
        assert_eq!(first.along, 0.15);
        // One that slows down is not moved between ticks.
        let slows = core_crystals(&spin(false, 0.5, 0), 0.5, 0, &mut Fixed(0.0))[0];
        assert_eq!(slows.turns[..2], [80.0, 40.0]);
    }

    #[test]
    fn crystals_flicker_a_little_in_block_light_alone() {
        let (mut least, mut most) = (u32::MAX, 0);
        for tick in 0..200 {
            for crystal in core_crystals(&Spin::default(), 0.0, tick, &mut Fixed(0.3)) {
                assert_eq!(crystal.light & 0xFF, 0);
                least = least.min(crystal.light >> 8);
                most = most.max(crystal.light >> 8);
            }
        }
        assert!((178..=180).contains(&least), "{least}");
        assert!((209..=210).contains(&most), "{most}");
    }

    #[test]
    fn rays_grow_for_ten_ticks_then_only_turn() {
        assert_eq!(rays(0, &mut Fixed(0.5))[0].ends, [[0.0; 3]; 3].map(|e| e));
        let [young, old] = [5, 510].map(|tick| rays(tick, &mut Fixed(0.5))[7]);
        assert!((old.ends[2][1] - 0.5).abs() < 1e-6);
        assert!((young.ends[2][1] - 0.25).abs() < 1e-6);
        assert!((old.ends[2][2] - 2.0 / 30.0).abs() < 1e-6);
        assert_eq!(old.turns[..5], [180.0; 5]);
        assert!((old.turns[5] - 180.0 - 367.2).abs() < 1e-3);
    }

    #[test]
    fn the_cubes_of_a_capacitor_bob_around_eight_places() {
        let still = capacitor_cubes([-3, 70, 9], 0, &mut Fixed(0.0));
        let corners = still.map(|cube| cube.corner.map(|at| (at * 100.0).round() as i32));
        let mut sorted = corners;
        sorted.sort_unstable();
        sorted
            .windows(2)
            .for_each(|pair| assert_ne!(pair[0], pair[1]));
        assert!(corners.iter().flatten().all(|at| [15, 55].contains(at)));
        for tick in 0..500 {
            let moved = capacitor_cubes([-3, 70, 9], tick, &mut Fixed(0.9));
            for (cube, still) in moved.iter().zip(&still) {
                for axis in 0..3 {
                    assert!((cube.corner[axis] - still.corner[axis]).abs() <= 0.0201);
                }
            }
        }
    }

    #[test]
    fn a_capacitor_goes_from_white_to_magenta() {
        assert_eq!(capacitor_tint(0), 0xFF_FFFF);
        // 0.2 of 255 is 51, and 51 / 220 of 255 is 59.
        assert_eq!(capacitor_tint(100), 0xFF_3BFF);
        // The item, at 50.
        assert_eq!(capacitor_tint(50), 0xFF_B1FF);
        let all: Vec<_> = (0..=100).map(capacitor_tint).collect();
        assert!(all.windows(2).all(|pair| pair[1] <= pair[0]));
        // More than it can hold, by a command.
        assert_eq!(capacitor_tint(i16::MAX), 0xFF_00FF);
    }

    #[test]
    fn a_beam_runs_from_the_core_to_the_node() {
        let from = [4.5, 61.5, -8.5];
        for to in [
            [14.5, 61.5, -8.5],
            [1.0, 50.0, -20.0],
            [4.5, 80.0, -8.5],
            [4.5, 40.0, -8.5],
        ] {
            for blade in beam_blades(from, to, 3.0, 1234.5) {
                let [far_a, near_a, near_b, far_b] = blade.corners;
                assert!(near(middle(near_a, near_b), from), "{to:?}");
                assert!(near(middle(far_a, far_b), to), "{to:?}");
                let width = |a: [f64; 3], b: [f64; 3]| {
                    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
                };
                assert!((width(near_a, near_b) - 0.3).abs() < 1e-9);
                assert!((width(far_a, far_b) - 0.9).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn its_sheet_repeats_once_a_block_and_slides_to_the_core() {
        let blades = |time| beam_blades([0.0; 3], [0.0, 0.0, 10.0], 1.0, time);
        for (i, blade) in blades(2.0).into_iter().enumerate() {
            let [far, near, ..] = blade.uv;
            assert!((far[1] - near[1] - 10.0).abs() < 1e-5);
            assert!((near[1] - (-0.6 + i as f32 / 3.0)).abs() < 1e-5);
        }
        // A place on the sheet comes closer to the core as `v` there grows.
        assert!(blades(3.0)[0].uv[1][1] > blades(2.0)[0].uv[1][1]);
    }

    #[test]
    fn a_core_renews_its_beams_every_20_ticks_until_it_stops() {
        let node = |key| (key == 3).then_some(([9.0, 60.0, 2.0], 250));
        let mut beams = Beams::new();
        beams.tick(&[([0, 60, 0], spin(true, 1.0, 19))], node);
        assert_eq!(beams.iter().count(), 0);
        for count in 20..=60 {
            beams.tick(&[([0, 60, 0], spin(true, 1.0, count))], node);
            assert_eq!(beams.iter().count(), 1, "{count}");
        }
        let beam = *beams.iter().next().unwrap();
        assert_eq!((beam.from, beam.to), ([0.5, 61.5, 0.5], [9.0, 60.0, 2.0]));
        assert_eq!(beam.ends, [2.5, 1.25]);
        for _ in 0..20 {
            beams.tick(&[], node);
            assert_eq!(beams.iter().count(), 1);
        }
        beams.tick(&[], node);
        assert_eq!(beams.iter().count(), 0);
    }

    #[test]
    fn a_node_the_client_does_not_know_gets_no_beam() {
        let mut beams = Beams::new();
        beams.tick(&[([0, 60, 0], spin(true, 1.0, 20))], |_| None);
        assert_eq!(beams.iter().count(), 0);
    }
}
