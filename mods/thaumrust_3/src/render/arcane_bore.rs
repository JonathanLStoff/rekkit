use super::crystals::{Blade, blades};
use super::devices::Cuboid;
use crate::arcane_bore_dig::{angles, dig_ticks, swing};
use rekkit_core::side::Direction;

pub const SHEET: [u32; 2] = [128, 64];
pub const JAR_SHEET: [u32; 2] = [64, 32];

const fn part(sheet: [i32; 2], origin: [f32; 3], size: [f32; 3], up: f32) -> Cuboid {
    Cuboid {
        sheet,
        origin,
        size,
        pivot: [0.0, up, 0.0],
    }
}

pub const STAND: [(&str, Cuboid); 4] = [
    (
        "base",
        part([0, 32], [-6.0, 0.0, -6.0], [12.0, 2.0, 12.0], 0.0),
    ),
    (
        "side1",
        part([0, 0], [-2.0, 2.0, -5.5], [4.0, 8.0, 1.0], 0.0),
    ),
    (
        "side2",
        part([0, 0], [-2.0, 2.0, 4.5], [4.0, 8.0, 1.0], 0.0),
    ),
    (
        "crossbar",
        part([0, 48], [-1.0, -1.0, -6.0], [2.0, 2.0, 12.0], 8.0),
    ),
];

pub const NOZZLE: [(&str, Cuboid); 2] = [
    (
        "front",
        part([30, 14], [4.0, -2.5, -2.5], [4.0, 5.0, 5.0], 8.0),
    ),
    (
        "middle",
        part([0, 14], [-2.0, -4.0, -4.0], [6.0, 8.0, 8.0], 8.0),
    ),
];

pub const EMITTER: [(&str, Cuboid); 5] = [
    ("knob", part([66, 0], [-2.0, 12.0, -2.0], [4.0; 3], 0.0)),
    (
        "cross1",
        part([56, 16], [-2.0, 0.0, -2.0], [4.0, 1.0, 4.0], 8.0),
    ),
    (
        "cross2",
        part([56, 24], [-3.0, 4.0, -3.0], [6.0, 1.0, 6.0], 0.0),
    ),
    (
        "cross3",
        part([56, 16], [-2.0, 0.0, -2.0], [4.0, 1.0, 4.0], 0.0),
    ),
    (
        "rod",
        part([56, 0], [-1.0, 1.0, -1.0], [2.0, 11.0, 2.0], 0.0),
    ),
];

pub const JAR: [(&str, Cuboid); 1] = [(
    "core",
    part([0, 0], [-5.0, -12.0, -5.0], [10.0, 12.0, 10.0], 0.0),
)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vortex {
    pub back: f32,

    pub way: f32,

    pub tilt: f32,
    pub size: f32,
}

pub const VORTICES: [Vortex; 3] = [
    Vortex {
        back: 0.17,
        way: -1.0,
        tilt: 10.0,
        size: 0.4,
    },
    Vortex {
        back: 0.21,
        way: 1.0,
        tilt: 10.0,
        size: 0.3,
    },
    Vortex {
        back: 0.25,
        way: -1.0,
        tilt: -10.0,
        size: 0.2,
    },
];

pub fn vortex_spin(vortex: &Vortex, time: f64) -> f32 {
    vortex.way * (time.rem_euclid(45.0) * 8.0) as f32
}

const IDLE: i32 = 100;

const BEAM: i32 = 64;

const EASE: f32 = 0.9;

#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    facing: Direction,

    angles: [i32; 2],
    speeds: [i32; 2],

    aside: [f32; 2],
    wanted: [f32; 2],
    steps: [f32; 2],

    paused: i32,
    max_pause: i32,
    target: Option<[i32; 3]>,
    beam_length: i32,
    emitter: i32,
    beam: Option<Beam>,
}

pub trait Sight {
    fn hardness(&self, pos: [i32; 3]) -> Option<f32>;

    fn hit(&self, from: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]>;

    fn near(&self, at: [f64; 3]) -> bool;
}

impl Head {
    pub fn new(facing: Direction) -> Self {
        Self {
            facing,
            angles: angles(Direction::Up),
            speeds: [0; 2],
            aside: [0.0; 2],
            wanted: [0.0; 2],
            steps: [0.0; 2],
            paused: IDLE,
            max_pause: IDLE,
            target: None,
            beam_length: 0,
            emitter: 0,
            beam: None,
        }
    }

    pub fn dig(&mut self, target: [i32; 3]) {
        self.target = Some(target);
    }

    fn face(&mut self, facing: Direction) {
        if facing != self.facing {
            self.facing = facing;
            self.target = None;
            self.paused = IDLE;
            self.wanted = [0.0; 2];
            self.steps = [0.0; 2];
        }
    }

    pub fn tick(&mut self, pos: [i32; 3], facing: Direction, running: bool, sight: &impl Sight) {
        self.face(facing);
        let to = angles(facing);
        for ((angle, speed), to) in self.angles.iter_mut().zip(&mut self.speeds).zip(to) {
            swing(angle, speed, to);
        }
        if running && self.angles == to {
            self.work(pos, sight);
        } else {
            let over = self.emitter % 90;
            if over != 0 {
                self.emitter += (90 - over).min(10);
            }
            self.aside = self.aside.map(|by| by * EASE);
        }
        if self.beam.as_mut().is_some_and(|beam| !beam.tick()) {
            self.beam = None;
        }
    }

    fn work(&mut self, pos: [i32; 3], sight: &impl Sight) {
        self.paused = self.paused.saturating_add(1);
        if self.beam_length > 0 && self.paused > self.max_pause {
            self.beam_length -= 1;
        }
        if let Some(target) = self.target.take() {
            self.paused = 0;
            self.beam_length = BEAM;

            let ticks = sight
                .hardness(target)
                .map(|hardness| dig_ticks(hardness, 0));
            self.max_pause = 10 + ticks.unwrap_or(10);
            self.follow(std::array::from_fn(|i| f64::from(pos[i] - target[i])));
        }
        if self.paused < self.max_pause {
            for i in 0..2 {
                if self.aside[i] < self.wanted[i] {
                    self.aside[i] += self.steps[i];
                } else if self.aside[i] > self.wanted[i] {
                    self.aside[i] -= self.steps[i];
                }
            }
        } else {
            self.aside = self.aside.map(|by| by * EASE);
        }
        self.steps = self.steps.map(|step| step * EASE);

        let middle = middle(pos);
        let aim = self.aim();
        let along = |far: f64| std::array::from_fn(|i| middle[i] + aim[i] * far);
        let end = along(f64::from(self.beam_length));
        let hit = sight.hit(along(1.0), end);
        self.emitter = (self.emitter + self.beam_length / 6) % 360;
        match &mut self.beam {
            Some(beam) => beam.point(end, hit),
            None if sight.near(middle) => self.beam = Some(Beam::new(end, hit)),
            None => {}
        }
    }

    fn follow(&mut self, from: [f64; 3]) {
        let [x, y, z] = from;
        let turn = z.atan2(x).to_degrees() as f32;
        let tilt = 90.0 - y.atan2(x.hypot(z)).to_degrees() as f32;
        self.wanted[0] = wrapped(self.angles[0]) + turn;
        if self.facing == Direction::East {
            if self.wanted[0] > 180.0 {
                self.wanted[0] -= 360.0;
            }
            if self.wanted[0] < -180.0 {
                self.wanted[0] += 360.0;
            }
        }
        self.wanted[1] = tilt - self.angles[1] as f32;
        if matches!(self.facing, Direction::Down | Direction::Up) {
            self.wanted[1] += 180.0;
            if self.aside[0] - self.wanted[0] >= 180.0 {
                self.aside[0] -= 360.0;
            }
            if self.aside[0] - self.wanted[0] <= -180.0 {
                self.aside[0] += 360.0;
            }
        }
        for i in 0..2 {
            self.steps[i] = ((self.aside[i] - self.wanted[i]) / 6.0).abs();
        }
    }

    fn aim(&self) -> [f64; 3] {
        let [turn, tilt] =
            [0, 1].map(|i| f64::from(self.angles[i] as f32 + 90.0 - self.aside[i]).to_radians());
        [turn.sin() * tilt.cos(), tilt.sin(), turn.cos() * tilt.cos()]
    }

    pub fn turns(&self, partial: f32) -> [f32; 2] {
        std::array::from_fn(|i| {
            self.angles[i] as f32 - self.aside[i] + partial * self.speeds[i] as f32
        })
    }

    pub fn emitter(&self) -> f32 {
        self.emitter as f32
    }

    pub fn beam(&self) -> Option<&Beam> {
        self.beam.as_ref()
    }
}

fn wrapped(degrees: i32) -> f32 {
    ((degrees + 180).rem_euclid(360) - 180) as f32
}

fn middle(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}

pub const BEAM_SIGHT: f64 = 50.0;

const BEAM_HALF: f64 = 0.15;
const BEAM_ALPHA: f32 = 0.4;

pub const FLASH_FRAMES: i32 = 16;
pub const FLASH_ALPHA: f32 = 0.66;

pub const BEAMS: [([f32; 3], f64); 2] = [
    ([0.0, 1.0, 0x66 as f32 / 255.0], 1.0),
    ([1.0, 0x88 as f32 / 255.0, 0x55 as f32 / 255.0], -1.0),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Beam {
    to: [f64; 3],

    end: f64,
    age: i32,
    life: i32,
    flash: i32,
}

impl Beam {
    fn new(end: [f64; 3], hit: Option<[f64; 3]>) -> Self {
        let mut beam = Self {
            to: end,
            end: 0.0,
            age: 0,
            life: 8,
            flash: 0,
        };
        beam.point(end, hit);
        beam
    }

    fn point(&mut self, end: [f64; 3], hit: Option<[f64; 3]>) {
        self.to = hit.unwrap_or(end);
        (self.end, self.flash) = if hit.is_some() { (2.0, 5) } else { (0.0, 0) };
        self.life = self.life.max(self.age + 4);
    }

    fn tick(&mut self) -> bool {
        self.flash = (self.flash - 1).max(0);
        self.age += 1;
        self.age <= self.life
    }

    pub fn alpha(&self) -> f32 {
        let left = self.life - self.age;
        BEAM_ALPHA - (4 - left).max(0) as f32 * 0.1
    }

    pub fn blades(&self, pos: [i32; 3], way: f64, time: f64, partial: f32) -> [Blade; 3] {
        let from = middle(pos);
        let size = ((f64::from(self.age - 1) + f64::from(partial)) / 4.0).clamp(0.0, 1.0);
        let to = std::array::from_fn(|i| from[i] + (self.to[i] - from[i]) * size);
        let half = BEAM_HALF * size;
        let spin = time.rem_euclid(72.0) * 5.0;
        let slide = (way * time * 0.2).rem_euclid(1.0);
        blades(from, to, [half, half * self.end], spin, slide)
    }

    pub fn flash(&self) -> Option<([f64; 3], f64, i32)> {
        let half = self.end / 2.0 / f64::from(6 - self.flash);
        (self.flash > 0).then_some((self.to, half, self.age % FLASH_FRAMES))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [10, 64, -20];

    struct World {
        hardness: Option<f32>,
        wall: Option<f64>,
        near: bool,
    }

    const OPEN: World = World {
        hardness: Some(1.5),
        wall: None,
        near: true,
    };

    impl Sight for World {
        fn hardness(&self, _: [i32; 3]) -> Option<f32> {
            self.hardness
        }
        fn hit(&self, from: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]> {
            let way: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
            let long = way.iter().map(|v| v * v).sum::<f64>().sqrt();
            let wall = self.wall.filter(|wall| *wall < long)?;
            Some(std::array::from_fn(|i| from[i] + way[i] / long * wall))
        }
        fn near(&self, _: [f64; 3]) -> bool {
            self.near
        }
    }

    fn close(a: [f64; 3], b: [f64; 3], by: f64) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < by)
    }

    fn before(facing: Direction, far: i32, aside: i32) -> [i32; 3] {
        let step = facing.offset();
        let side = if step[1] == 0 { 1 } else { 0 };
        std::array::from_fn(|i| POS[i] + step[i] * far + if i == side { aside } else { 0 })
    }

    fn way_to(target: [i32; 3]) -> [f64; 3] {
        let way: [f64; 3] = std::array::from_fn(|i| f64::from(target[i] - POS[i]));
        let long = way.iter().map(|v| v * v).sum::<f64>().sqrt();
        way.map(|v| v / long)
    }

    fn at_rest(facing: Direction) -> Head {
        let mut head = Head::new(facing);
        head.angles = angles(facing);
        head
    }

    #[test]
    fn a_bore_newly_seen_points_up_and_swings_to_its_side() {
        for facing in Direction::ALL {
            let mut head = Head::new(facing);
            assert_eq!(head.turns(0.0), [0.0; 2], "{facing:?}");
            let mut ticks = 0;
            while head != at_rest(facing) {
                head.tick(POS, facing, false, &OPEN);
                ticks += 1;
                assert!(ticks < 200, "{facing:?}");
            }
            assert_eq!(ticks > 10, facing != Direction::Up, "{facing:?}: {ticks}");
        }
    }

    #[test]
    fn at_rest_it_points_to_its_side() {
        for facing in Direction::ALL {
            let head = at_rest(facing);
            assert!(
                close(head.aim(), facing.offset().map(f64::from), 1e-6),
                "{facing:?}"
            );
        }
    }

    #[test]
    fn what_is_drawn_points_where_it_aims() {
        for facing in Direction::ALL {
            let mut head = at_rest(facing);
            head.dig(before(facing, 3, 1));
            for _ in 0..5 {
                head.tick(POS, facing, true, &OPEN);
            }
            let [turn, tilt] = head.turns(0.0).map(|v| f64::from(v).to_radians());
            let drawn = [
                -tilt.sin() * turn.cos(),
                tilt.cos(),
                tilt.sin() * turn.sin(),
            ];
            assert!(close(drawn, head.aim(), 1e-4), "{facing:?}");
        }
    }

    #[test]
    fn it_follows_a_block_and_comes_back() {
        for facing in Direction::ALL {
            for aside in [-2, 0, 2] {
                let target = before(facing, 4, aside);
                let mut head = at_rest(facing);
                head.dig(target);
                for _ in 0..19 {
                    head.tick(POS, facing, true, &OPEN);
                }
                let aim = head.aim();
                assert!(
                    close(aim, way_to(target), 0.1),
                    "{facing:?} {aside}: {aim:?}"
                );
                for _ in 0..200 {
                    head.tick(POS, facing, false, &OPEN);
                }
                assert!(close(head.aim(), facing.offset().map(f64::from), 1e-3));
            }
        }
    }

    #[test]
    fn it_swings_to_a_new_side_before_it_works_there() {
        let mut head = Head::new(Direction::Up);
        head.dig(before(Direction::Up, 2, 0));
        head.tick(POS, Direction::North, true, &OPEN);
        assert!(head.target.is_none(), "the old block is forgotten");
        head.dig(before(Direction::North, 2, 0));
        let mut ticks = 0;
        while head.angles != angles(Direction::North) {
            assert!(head.beam().is_none() && head.target.is_some());
            head.tick(POS, Direction::North, true, &OPEN);
            ticks += 1;
            assert!(ticks < 200);
        }
        assert!(ticks > 10);
        assert_eq!(head.turns(0.0)[1].round(), 90.0);
        head.tick(POS, Direction::North, true, &OPEN);
        assert!(head.beam().is_some());
    }

    #[test]
    fn a_swing_is_drawn_between_the_ticks() {
        let mut head = Head::new(Direction::Up);
        for _ in 0..4 {
            head.tick(POS, Direction::West, false, &OPEN);
        }
        let ahead = head.turns(1.0);
        head.tick(POS, Direction::West, false, &OPEN);
        assert_eq!(head.turns(0.0), ahead);
    }

    #[test]
    fn it_follows_a_block_as_long_as_a_plain_pickaxe_takes() {
        for (hardness, ticks) in [(None, 20), (Some(1.5), 20), (Some(50.0), 110)] {
            let mut head = Head::new(Direction::Up);
            head.dig(before(Direction::Up, 2, 1));
            head.tick(POS, Direction::Up, true, &World { hardness, ..OPEN });
            assert_eq!(head.max_pause, ticks);
        }
    }

    #[test]
    fn the_emitter_spins_ten_degrees_a_tick_and_rests_at_a_quarter() {
        let mut head = Head::new(Direction::Up);
        head.tick(POS, Direction::Up, true, &OPEN);
        assert_eq!(head.emitter(), 0.0, "nothing to dig yet");
        head.dig(before(Direction::Up, 2, 0));
        for _ in 0..10 {
            head.tick(POS, Direction::Up, true, &OPEN);
        }
        assert_eq!(head.emitter(), 100.0);
        for _ in 0..20 {
            head.tick(POS, Direction::Up, false, &OPEN);
        }
        assert_eq!(head.emitter(), 180.0);
    }

    #[test]
    fn the_beams_end_at_what_they_hit_with_a_flash() {
        let wall = World {
            wall: Some(3.0),
            ..OPEN
        };

        let mut head = at_rest(Direction::Down);
        head.dig(before(Direction::Down, 4, 0));
        for _ in 0..40 {
            head.tick(POS, Direction::Down, true, &wall);
        }
        let beam = head.beam().unwrap();
        let (at, half, frame) = beam.flash().unwrap();

        assert!((at[1] - 60.5).abs() < 0.01, "{at:?}");
        assert_eq!((half, frame), (0.5, 40 % 16));
        assert!((beam.alpha() - 0.3).abs() < 1e-6);
        let [blade, ..] = beam.blades(POS, 1.0, 0.0, 1.0);
        let wide =
            |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
        let [far_left, left, right, far_right] = blade.corners;
        assert!((wide(left, right) - 0.3).abs() < 1e-6);
        assert!((wide(far_left, far_right) - 0.6).abs() < 1e-6);
        assert!((far_left[1] - 60.5).abs() < 0.2);

        head.tick(POS, Direction::Down, true, &OPEN);
        let beam = head.beam().unwrap();
        assert!(beam.flash().is_none(), "nothing is hit");
        let [blade, ..] = beam.blades(POS, 1.0, 0.0, 1.0);
        assert!(close(blade.corners[0], blade.corners[3], 1e-9), "a point");
    }

    #[test]
    fn the_beams_fade_when_the_power_goes() {
        let mut head = Head::new(Direction::Up);
        head.dig(before(Direction::Up, 4, 0));
        for _ in 0..20 {
            head.tick(POS, Direction::Up, true, &OPEN);
        }
        let mut alphas = Vec::new();
        while let Some(beam) = head.beam() {
            alphas.push((beam.alpha() * 10.0).round());
            head.tick(POS, Direction::Up, false, &OPEN);
        }
        assert_eq!(alphas, [3.0, 2.0, 1.0, 0.0]);
    }

    #[test]
    fn a_far_player_gets_no_new_beam() {
        let far = World {
            near: false,
            ..OPEN
        };
        let mut head = Head::new(Direction::Up);
        head.dig(before(Direction::Up, 4, 0));
        head.tick(POS, Direction::Up, true, &far);
        assert!(head.beam().is_none());
        head.tick(POS, Direction::Up, true, &OPEN);
        head.tick(POS, Direction::Up, true, &far);
        assert!(head.beam().is_some());
    }

    #[test]
    fn the_light_in_the_two_beams_runs_opposite_ways() {
        let mut head = Head::new(Direction::Up);
        head.dig(before(Direction::Up, 4, 0));
        for _ in 0..10 {
            head.tick(POS, Direction::Up, true, &OPEN);
        }
        let beam = head.beam().unwrap();
        let shift = |way| {
            let at = |time| beam.blades(POS, way, time, 1.0)[0].uv[1][1];
            at(1.0) - at(0.0)
        };
        assert!((shift(1.0) - 0.2).abs() < 1e-5);
        assert!((shift(-1.0) - 0.8).abs() < 1e-5, "0.2 back, a sheet on");
    }

    #[test]
    fn the_discs_turn_once_in_45_ticks() {
        let [first, second, _] = VORTICES;
        assert_eq!(vortex_spin(&first, 90.0), 0.0);
        assert_eq!(vortex_spin(&first, 10.0), -80.0);
        assert_eq!(vortex_spin(&second, 10.0), 80.0);
    }
}
