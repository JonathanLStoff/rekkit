use std::f64::consts::PI;

use rekkit_core::side::Direction;

pub const TURN_SPEED: f32 = 4.0;

pub const SNAP_RANGE: f32 = 4.1;

pub const PITCH_LIMIT: f32 = 60.0;

pub const MAX_HEALTH: i32 = 100;

pub const NBT_YAW: &str = "yaw";

pub const NBT_PITCH: &str = "pitch";

pub const NBT_HEALTH: &str = "hp";

pub const NBT_DIR: &str = "dir";

#[derive(Debug, Clone, PartialEq)]
pub struct Turret {
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub health: i32,

    pub platform_dir: Direction,
}

impl Default for Turret {
    fn default() -> Self {
        Self {
            target_yaw: 0.0,
            target_pitch: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            health: MAX_HEALTH,
            platform_dir: Direction::Down,
        }
    }
}

impl Turret {
    pub fn load(target_yaw: f32, target_pitch: f32, health: i32, dir: i32) -> Self {
        let platform_dir = usize::try_from(dir)
            .ok()
            .and_then(|i| Direction::ALL.get(i))
            .copied()
            .unwrap_or(Direction::Down);
        Self {
            target_yaw,
            target_pitch,
            health,
            platform_dir,
            ..Self::default()
        }
    }

    pub fn set_rotation(&mut self, yaw: f32, pitch: f32) {
        self.target_yaw = yaw;
        self.target_pitch = pitch;
    }

    pub fn set_deploy_side(&mut self, side: Direction) {
        self.platform_dir = side.opposite();
    }

    pub fn is_dead(&self) -> bool {
        self.health <= 0
    }

    pub fn update_rotation(&mut self) {
        self.yaw = turn(self.yaw, self.target_yaw);
        self.pitch = turn(self.pitch, self.target_pitch);
        self.pitch = wrap180(self.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT));
        self.target_yaw = wrap180(self.target_yaw);
        self.target_pitch = wrap180(self.target_pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT));
    }

    pub fn muzzle(&self, block: [i32; 3]) -> [f64; 3] {
        let dir = delta_from_rotation(self.target_yaw, self.target_pitch - 10.0);
        let [x, y, z] = block.map(|c| f64::from(c) + 0.5);
        [x + dir[0] * 0.5, y + dir[1] * 0.5, z + dir[2] * 0.5]
    }

    pub fn look_at(&mut self, muzzle: [f64; 3], target: [f64; 3]) {
        self.target_yaw = yaw_to(muzzle, target);
        self.target_pitch = pitch_to(muzzle, target);
    }

    pub fn is_looking_at(&self, muzzle: [f64; 3], target: [f64; 3], allowed: f32) -> bool {
        angle_dif(self.yaw, yaw_to(muzzle, target)) <= allowed
            && angle_dif(self.pitch, pitch_to(muzzle, target)) <= allowed
    }
}

fn turn(current: f32, target: f32) -> f32 {
    if (current - target).abs() <= 0.001 {
        return current;
    }
    let next = if current > target {
        current - TURN_SPEED
    } else {
        current + TURN_SPEED
    };
    if (next - target).abs() < SNAP_RANGE {
        target
    } else {
        next
    }
}

pub fn wrap180(angle: f32) -> f32 {
    let mut a = angle % 360.0;
    if a >= 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

pub fn delta_from_rotation(yaw: f32, pitch: f32) -> [f64; 3] {
    let yaw = -f64::from(yaw).to_radians() - PI;
    let pitch = -f64::from(pitch).to_radians();
    let v = -pitch.cos();
    [yaw.sin() * v, pitch.sin(), yaw.cos() * v]
}

pub fn yaw_to(from: [f64; 3], to: [f64; 3]) -> f32 {
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    wrap180((dz.atan2(dx).to_degrees() - 90.0) as f32)
}

pub fn pitch_to(from: [f64; 3], to: [f64; 3]) -> f32 {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dz = to[2] - from[2];
    let horizontal = dx.hypot(dz);
    -wrap180(dy.atan2(horizontal).to_degrees() as f32)
}

pub fn angle_dif(a: f32, b: f32) -> f32 {
    wrap180(a.max(b) - a.min(b))
}

const EPS: f32 = 0.001;

const IDLE_DEFAULT: i32 = 20;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Idle(i32),

    RotateTo { yaw: f32, pitch: f32 },

    RotateBy { yaw: f32, pitch: f32 },

    Repeat(Repeat),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeat {
    tasks: i32,
    goal: i32,
    cur: i32,
    initialised: bool,
}

impl Repeat {
    pub fn new(tasks: i32, reps: i32) -> Self {
        Self {
            tasks: tasks.max(0),
            goal: if reps == 0 { -1 } else { reps },
            cur: 0,
            initialised: false,
        }
    }

    fn end(&mut self, current: isize) -> isize {
        if self.cur >= self.goal && self.goal != -1 {
            self.initialised = false;
            current
        } else {
            self.cur += 1;
            if self.tasks > 0 {
                current - self.tasks as isize - 1
            } else {
                -2
            }
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Runner {
    left: i32,
    yaw: f32,
    pitch: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Queue {
    tasks: Vec<Action>,
    current: isize,
    last: Option<isize>,
    run: Runner,
}

impl Queue {
    pub fn push(&mut self, action: Action) {
        self.tasks.push(action);
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn clear(&mut self) {
        self.tasks.clear();
        self.current = 0;
        self.last = None;
    }

    pub fn update(&mut self, turret: &mut Turret) {
        if self.tasks.is_empty() {
            return;
        }
        if self.current >= self.tasks.len() as isize {
            self.clear();
            return;
        }
        if self.current < 0 {
            self.current = 0;
            self.last = None;
        }
        let index = self.current as usize;
        if self.last != Some(self.current) {
            self.last = Some(self.current);
            self.run = start(&mut self.tasks[index], turret);
        }
        if step(&self.tasks[index], &mut self.run, turret) {
            return;
        }
        let next = match &mut self.tasks[index] {
            Action::Repeat(rep) => rep.end(self.current),
            _ => self.current,
        };
        self.current = next + 1;
    }

    pub fn patrol(&mut self, turret: &mut Turret, roll: impl FnMut(u32) -> u32) {
        self.update(turret);
        if self.is_empty() {
            self.clear();
            self.tasks = sweep(roll);
        }
    }
}

fn sweep(mut roll: impl FnMut(u32) -> u32) -> Vec<Action> {
    let mut draw = |bound: u32, base: i32| roll(bound) as i32 + base;
    vec![
        Action::RotateTo {
            yaw: draw(60, 30) as f32,
            pitch: 0.0,
        },
        Action::Idle(draw(50, 10)),
        Action::RotateTo {
            yaw: -(draw(60, 30) as f32),
            pitch: 0.0,
        },
        Action::Idle(draw(50, 10)),
        Action::RotateTo {
            yaw: draw(60, 30) as f32,
            pitch: 0.0,
        },
        Action::Idle(draw(50, 10)),
    ]
}

fn start(action: &mut Action, turret: &Turret) -> Runner {
    match action {
        Action::Idle(ticks) => Runner {
            left: if *ticks > 0 { *ticks } else { IDLE_DEFAULT },
            ..Runner::default()
        },
        Action::RotateTo { yaw, pitch } => Runner {
            yaw: loop_into(*yaw, 0.0, 360.0, 360.0),
            pitch: loop_into(*pitch, -30.0, 30.0, 30.0),
            ..Runner::default()
        },
        Action::RotateBy { yaw, pitch } => Runner {
            yaw: loop_into(turret.target_yaw + *yaw, 0.0, 360.0, 360.0),
            pitch: loop_into(turret.target_pitch + *pitch, -60.0, 60.0, 60.0),
            ..Runner::default()
        },
        Action::Repeat(rep) => {
            if !rep.initialised {
                rep.initialised = true;
                rep.cur = 0;
            }
            Runner::default()
        }
    }
}

fn step(action: &Action, run: &mut Runner, turret: &mut Turret) -> bool {
    match action {
        Action::Idle(_) => {
            if run.left > 0 {
                run.left -= 1;
                true
            } else {
                false
            }
        }
        Action::RotateTo { .. } => {
            turret.set_rotation(wrap180(run.yaw), run.pitch);
            turning(turret)
        }
        Action::RotateBy { .. } => {
            if (turret.target_yaw - wrap180(run.yaw)).abs() > EPS {
                turret.target_yaw = wrap180(run.yaw);
            }
            if (turret.target_pitch - run.pitch).abs() > EPS {
                turret.target_pitch = run.pitch;
            }
            turning(turret)
        }
        Action::Repeat(_) => false,
    }
}

fn turning(turret: &Turret) -> bool {
    (turret.pitch - turret.target_pitch).abs() > EPS || (turret.yaw - turret.target_yaw).abs() > EPS
}

fn loop_into(mut value: f32, low: f32, high: f32, step: f32) -> f32 {
    while value > high {
        value -= step;
    }
    while value < low {
        value += step;
    }
    value
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    #[test]
    fn rotate_by_ends_on_its_target() {
        let mut turret = Turret::default();
        let mut queue = Queue::default();
        queue.push(Action::RotateBy {
            yaw: 90.0,
            pitch: 0.0,
        });
        for _ in 0..200 {
            queue.update(&mut turret);
            turret.update_rotation();
        }
        assert!(queue.is_empty());
        assert!((turret.yaw - 90.0).abs() < 0.01);
    }

    #[test]
    fn sweep_draws_in_order() {
        let tasks = sweep(|bound| bound - 1);
        assert_eq!(
            tasks[0],
            Action::RotateTo {
                yaw: 89.0,
                pitch: 0.0
            }
        );
        assert_eq!(tasks[1], Action::Idle(59));
        assert_eq!(
            tasks[2],
            Action::RotateTo {
                yaw: -89.0,
                pitch: 0.0
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_four_degrees_a_tick_then_snaps() {
        let mut t = Turret::default();
        t.set_rotation(10.0, 0.0);
        t.update_rotation();
        assert_eq!(t.yaw, 4.0);
        t.update_rotation();
        assert_eq!(t.yaw, 10.0);
    }

    #[test]
    fn pitch_and_targets_clamp_and_wrap() {
        let mut t = Turret::default();
        t.set_rotation(190.0, 90.0);
        t.update_rotation();
        assert_eq!(t.target_yaw, -170.0);
        assert_eq!(t.target_pitch, 60.0);
        assert!(t.pitch <= PITCH_LIMIT);
    }

    #[test]
    fn angle_dif_keeps_the_negative_wrap() {
        assert!(angle_dif(-170.0, 170.0) < 0.0);
        assert_eq!(angle_dif(10.0, 30.0), 20.0);
    }

    #[test]
    fn zero_rotation_points_plus_z() {
        let d = delta_from_rotation(0.0, 0.0);
        assert!(d[0].abs() < 1e-9 && d[1].abs() < 1e-9);
        assert!((d[2] - 1.0).abs() < 1e-9);
    }
}
