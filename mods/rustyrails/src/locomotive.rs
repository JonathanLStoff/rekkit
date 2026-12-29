//! The steam locomotive's rules: its water, steam, fuel and heat, its mode and speed, and the push it gets.
//! Facts and sources: planning/mods/rustyrails.parts/carts.md, part 3.

use crate::boiler::{heat_step, HEAT_START};
use serde::{Deserialize, Serialize};

pub const WATER_MB: f32 = 4000.0;
pub const STEAM_MB: f32 = 16000.0;
/// Steam for one refill of the go juice, or for one water turned to steam.
const REFILL_MB: f32 = 160.0;
/// Ticks of running one refill lasts.
const REFILL_TICKS: u32 = 3;
pub const HEAT_MAX: f32 = 500.0;
const DRIVE: f64 = 0.15;
const HIGH_SPEED_DRIVE: f64 = 0.525;
const DRAG: f64 = 0.9;
const IDLE_FUEL_INTERVAL: u32 = 8;
const CONVERSION_TICKS: u32 = 2;
const VENT_MB: f32 = 4.0;
/// Ticks the whistle waits before it sounds again.
pub const WHISTLE_DELAY: u32 = 160;
/// Ticks between the random whistles of a running locomotive.
pub const WHISTLE_INTERVAL: u32 = 256;
/// The temporary idle a high-speed track or a stop gives (`TrackLocomotive`/`TrackHighSpeed`).
pub const TRACK_IDLE: u32 = 20;

/// `EntityLocomotive.LocoMode`, in the Java's order (the track's mode index counts this order).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Running,
    Idle,
    Shutdown,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Running, Mode::Idle, Mode::Shutdown];
}

/// `EntityLocomotive.LocoSpeed`: each caps the cart's sideways speed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    #[default]
    Max,
    Slow,
    Slower,
    Slowest,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::Max, Speed::Slow, Speed::Slower, Speed::Slowest];

    /// The speed cap, None for no cap.
    fn cap(self) -> Option<f64> {
        match self {
            Speed::Max => None,
            Speed::Slow => Some(0.3),
            Speed::Slower => Some(0.2),
            Speed::Slowest => Some(0.1),
        }
    }
}

/// What the locomotive keeps. Colours and whistle pitch come from its item and go back into it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loco {
    pub mode: Mode,
    pub speed: Speed,
    /// Yaw flipped by `reverse`; the Java keeps it as `isInReverse`.
    pub reversed: bool,
    pub water: f32,
    pub steam: f32,
    /// Burn time left in the firebox.
    pub burn: f32,
    pub heat: f32,
    /// Ticks of go juice left.
    pub fuel: u32,
    /// Burn cycle counter, counts to `CONVERSION_TICKS`.
    pub cycle: u32,
    /// Ticks forced idle by a track.
    pub temp_idle: u32,
    pub whistle_delay: u32,
    pub primary: u8,
    pub secondary: u8,
    pub whistle_pitch: f32,
    /// The six inventory slots, as the Java's: 0 water in, 1 water out, 2 burn, 3-5 fuel. Each is an
    /// item id and how many (a stack of at most 64).
    pub slots: Vec<Option<(String, u32)>>,
    /// The one fuel stack of saves before `slots`; `migrate` moves it into the first fuel slot.
    pub stock: Option<(String, u32)>,
    /// Ticks a lockdown track still holds the cart (`Train#isTrainLockedDown`, kept to this cart).
    pub lock_ticks: u32,
}

impl Default for Loco {
    fn default() -> Self {
        Loco {
            mode: Mode::default(),
            speed: Speed::default(),
            reversed: false,
            water: 0.0,
            steam: 0.0,
            burn: 0.0,
            heat: HEAT_START,
            fuel: 0,
            cycle: 0,
            temp_idle: 0,
            whistle_delay: 0,
            primary: 0,
            secondary: 0,
            whistle_pitch: 1.0,
            slots: vec![None; 6],
            stock: None,
            lock_ticks: 0,
        }
    }
}

impl Loco {
    /// Makes `slots` six long, and moves an old save's one fuel stack into the first fuel slot.
    pub fn migrate(&mut self) {
        self.slots.resize(6, None);
        if let Some(old) = self.stock.take() {
            match (3..6).find(|&i| self.slots[i].is_none()) {
                Some(i) => self.slots[i] = Some(old),
                None => self.stock = Some(old),
            }
        }
    }

    /// `EntityLocomotive#isIdle`: a shut-down locomotive is never idle.
    pub fn is_idle(&self, locked: bool) -> bool {
        !self.is_shutdown() && (self.temp_idle > 0 || self.mode == Mode::Idle || locked)
    }

    pub fn is_shutdown(&self) -> bool {
        self.mode == Mode::Shutdown
    }

    /// `EntityLocomotive#isRunning`.
    pub fn is_running(&self, locked: bool) -> bool {
        self.fuel > 0 && self.mode == Mode::Running && !self.is_idle(locked) && !self.is_shutdown()
    }

    /// A lockdown track holds the cart: it counts as locked for two ticks from each hold.
    pub fn lock(&mut self) {
        self.lock_ticks = 2;
    }

    pub fn is_locked(&self) -> bool {
        self.lock_ticks > 0
    }

    /// `EntityLocomotive#forceIdle`.
    pub fn force_idle(&mut self, ticks: u32) {
        self.temp_idle = self.temp_idle.max(ticks);
    }

    /// `EntityLocomotive#whistle`: true when it sounds (no whistle is still counting down).
    pub fn whistle(&mut self) -> bool {
        if self.whistle_delay > 0 {
            return false;
        }
        self.whistle_delay = WHISTLE_DELAY;
        true
    }

    /// Water from a bucket: true when the tank took it (`EntityLocomotiveSteam` water tank).
    pub fn fill_water(&mut self, mb: f32) -> bool {
        if WATER_MB - self.water < mb {
            return false;
        }
        self.water += mb;
        true
    }

    /// One tick of the locomotive's own state, in the Java's order: timers, the burn cycle, then the fuel
    /// counter. `fuel` gives the burn time of one solid fuel, None when there is none. Returns whether
    /// the firebox burns this tick.
    pub fn tick(
        &mut self,
        clock: u32,
        locked: bool,
        fuel: &mut dyn FnMut() -> Option<f32>,
    ) -> bool {
        self.whistle_delay = self.whistle_delay.saturating_sub(1);
        self.temp_idle = self.temp_idle.saturating_sub(1);
        self.lock_ticks = self.lock_ticks.saturating_sub(1);
        if self.water <= 0.0 {
            self.mode = Mode::Shutdown;
        }
        if self.is_shutdown() || self.steam <= STEAM_MB - REFILL_MB {
            self.cycle += 1;
            if self.cycle >= CONVERSION_TICKS {
                self.cycle = 0;
                self.convert(fuel);
            }
        }
        let burning = self.burn > 0.0;
        self.heat = heat_step(self.heat, HEAT_MAX, burning, 1.0);
        if !burning {
            self.steam = (self.steam - VENT_MB).max(0.0);
        }
        self.update_fuel(clock, locked);
        burning
    }

    /// The burn cycle's conversion: solid fuel up to the need, then water to steam when hot enough.
    fn convert(&mut self, fuel: &mut dyn FnMut() -> Option<f32>) {
        let level = self.heat / HEAT_MAX;
        let needed = (6.4 * (5.0 - 4.0 * level)).round();
        if !self.is_shutdown() {
            while self.burn < needed {
                match fuel() {
                    Some(value) => self.burn += value,
                    None => break,
                }
            }
        }
        self.burn = (self.burn - needed).max(0.0);
        if self.heat >= 100.0 && self.water > 0.0 {
            self.water = (self.water - 1.0).max(0.0);
            self.steam = (self.steam + REFILL_MB).min(STEAM_MB);
        }
    }

    /// `EntityLocomotive#updateFuel`: the go juice counts down while running; a refill takes steam.
    fn update_fuel(&mut self, clock: u32, locked: bool) {
        if self.fuel > 0 {
            if self.is_running(locked)
                || (self.is_idle(locked) && clock.is_multiple_of(IDLE_FUEL_INTERVAL))
            {
                self.fuel -= 1;
            } else if self.is_shutdown() {
                self.fuel = 0;
            }
        }
        if self.fuel == 0 && !self.is_shutdown() {
            self.fuel = self.go_juice();
        }
    }

    /// `EntityLocomotiveSteam#getMoreGoJuice`: half a tank of steam buys one refill.
    fn go_juice(&mut self) -> u32 {
        if self.steam >= STEAM_MB / 2.0 {
            self.steam -= REFILL_MB;
            REFILL_TICKS
        } else {
            0
        }
    }

    /// The cart's new sideways speed `[x, z]` after one tick: drag, then the drive while running, then the
    /// speed cap. `yaw` in degrees; `high_speed` is the cart's HighSpeed flag.
    pub fn drive(&self, velocity: [f64; 2], yaw: f32, high_speed: bool, locked: bool) -> [f64; 2] {
        let [mut x, mut z] = [velocity[0] * DRAG, velocity[1] * DRAG];
        if self.is_running(locked) {
            let push = if high_speed { HIGH_SPEED_DRIVE } else { DRIVE };
            let yaw = f64::from(yaw).to_radians();
            x += yaw.cos() * push;
            z += yaw.sin() * push;
        }
        if let Some(cap) = self.speed.cap() {
            x = x.abs().min(cap).copysign(x);
            z = z.abs().min(cap).copysign(z);
        }
        [x, z]
    }

    /// A shut-down locomotive turns to face its own motion (`EntityLocomotive#j_`): the yaw flipped by 180
    /// when the speed points against the facing, above 0.05. None when it keeps its yaw.
    pub fn turned_when_shut(&self, velocity: [f64; 2], yaw: f32) -> Option<f32> {
        if !self.is_shutdown() {
            return None;
        }
        let limit = 0.05;
        let radians = f64::from(yaw).to_radians();
        let (cos, sin) = (radians.cos(), radians.sin());
        let [x, z] = velocity;
        let flip = (x > limit && cos < 0.0)
            || (x < -limit && cos > 0.0)
            || (z > limit && sin < 0.0)
            || (z < -limit && sin > 0.0);
        flip.then_some(yaw + 180.0)
    }

    /// `EntityLocomotive#reverse`: the yaw turns round and the speed reverses.
    pub fn reverse(&mut self, velocity: [f64; 2], yaw: f32) -> ([f64; 2], f32) {
        self.reversed = !self.reversed;
        ([-velocity[0], -velocity[1]], yaw + 180.0)
    }
}

/// `EntityLocomotive#getDamageToRoadKill`: what a hit does to a living thing in its way. A player in
/// overalls keeps the damage down, anyone else takes 50.
pub fn road_kill_damage(player_in_overalls: bool) -> f32 {
    if player_in_overalls {
        4.0
    } else {
        50.0
    }
}

/// Whether a hit counts: either sideways speed is above 0.2 (`EntityLocomotive#cartVelocityIsGreaterThan`).
pub fn hits(velocity: [f64; 2]) -> bool {
    velocity[0].abs() > 0.2 || velocity[1].abs() > 0.2
}
