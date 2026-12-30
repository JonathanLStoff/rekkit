//! How the ten projectiles fly, land, bounce and lie.
//!
//! One tick, by the hooks: [`Shot::begin_tick`]; on [`Step::Fly`] trace `pos` to `pos + vel`
//! (blocks, then targets), call [`hits::damage`](crate::hits::damage) with
//! [`hits::after_hit`](crate::hits::after_hit), or [`Shot::hit_ground`], then [`Shot::end_tick`].
//! After that, in every step, [`Shot::spin`], [`Shot::trail`], [`Fuse::tick`] for dynamite and
//! [`Tether::end_tick`](crate::tether::Tether::end_tick) for a flail's ball.

use crate::{add_scaled, length, look, sub, unit, Sound, V3};
use rekkit_core::util::XorShift64;

/// Width and height of every projectile's box.
pub const BOX: f64 = 0.5;
/// Targets are searched in the box stretched by the motion and grown by this.
pub const SEARCH_GROW: f64 = 1.0;
/// Each target's own box is grown by this for the trace.
pub const TARGET_GROW: f64 = 0.3;

const BLAST_DYNAMITE: f64 = 2.0;
const BLAST_BALL: f64 = 2.5;
const BLAST_POWERED_BALL: f64 = 5.0;
/// A landed shot stops this short of the hit point.
const SHORT_OF_HIT: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Bullet,
    Pellet,
    Bolt,
    Dart,
    Spear,
    Javelin,
    Knife,
    Flail,
    Dynamite,
    CannonBall,
}

impl Kind {
    /// Speed and spread from a hand; `draw` is the weapon's draw, 0 to 1 (a critical javelin's
    /// times 1.5). A cannon ball's are those of a cannon that is not powered.
    pub fn thrown(self, draw: f64) -> (f64, f64) {
        match self {
            Self::Bullet => (5.0, 1.0 / (draw / 3.0 + 0.02)),
            Self::Pellet => (5.0, 15.0),
            Self::Bolt => (4.0, 0.5 / (draw / 3.0 + 0.02)),
            Self::Dart => (3.0 * draw, 1.0),
            Self::Spear => (0.6, 3.0),
            Self::Javelin => (1.1 * draw, 3.0),
            Self::Knife => (0.8, 3.0),
            Self::Flail => (0.75, 3.0),
            Self::Dynamite => (0.7, 4.0),
            Self::CannonBall => (2.0, 2.0),
        }
    }

    /// Speed, spread and upward aim from a dispenser; None for what it does not shoot.
    pub fn dispensed(self) -> Option<(f64, f64, f64)> {
        match self {
            Self::Bullet => Some((5.0, 3.0, 0.0)),
            Self::Pellet => Some((5.0, 15.0, 0.0)),
            Self::Bolt | Self::Dart => Some((5.0, 4.0, 0.0)),
            Self::Javelin => Some((1.1, 4.0, 0.1)),
            Self::Dynamite => Some((1.0, 4.0, 0.1)),
            Self::CannonBall => Some((2.0, 2.0, 0.1)),
            Self::Spear | Self::Knife | Self::Flail => None,
        }
    }

    pub fn drag(self) -> f64 {
        match self {
            Self::Bullet => 0.98,
            Self::CannonBall => 0.97,
            _ => 0.99,
        }
    }

    /// Blocks a tick lost each tick; bullets and pellets fall only once they are slow.
    pub fn gravity(self, speed: f64) -> f64 {
        match self {
            Self::Bullet if speed >= 3.0 => 0.0,
            Self::Bullet => 0.07,
            Self::Pellet if speed >= 2.0 => 0.0,
            Self::Pellet => 0.04,
            Self::Bolt | Self::Spear | Self::Dynamite => 0.05,
            Self::Dart | Self::Javelin | Self::Knife | Self::Flail | Self::CannonBall => 0.03,
        }
    }

    /// Ticks it shakes after landing.
    pub fn shake(self) -> u32 {
        match self {
            Self::Spear | Self::Javelin => 10,
            Self::Bolt | Self::Dart | Self::Knife => 4,
            _ => 0,
        }
    }

    /// Whether it turns to its motion; a knife does so only once it has touched ground.
    pub fn aims(self, been_in_ground: bool) -> bool {
        match self {
            Self::Bullet | Self::Pellet | Self::Dynamite => false,
            Self::Knife => been_in_ground,
            _ => true,
        }
    }

    /// Whether a player can pick it up at all; dynamite is nobody's, so it never can be.
    fn gives_item(self) -> bool {
        !matches!(
            self,
            Self::Bullet | Self::Pellet | Self::Flail | Self::Dynamite
        )
    }
}

/// What a [`Shot::begin_tick`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// In the air: trace, hit, then [`Shot::end_tick`].
    Fly,
    /// Stuck; nothing to trace.
    Rest,
    /// Its block changed: it flies again from the next tick.
    Loose,
    /// It lay too long: remove it.
    Gone,
}

/// What the block it hit is like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Stone,
    Iron,
    Other,
}

/// The side of the block it hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    NorthSouth,
    EastWest,
}

/// What came of [`Shot::hit_ground`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Landing {
    /// It sticks: remember the block; play [`hits::hit_sound`](crate::hits::hit_sound).
    Stuck,
    /// A bullet or pellet bounced: play the sound at the block.
    Ricochet(Sound),
    /// Dynamite bounced off a side or ceiling.
    Bounced(Sound),
    /// A cannon ball blew up: remove it, no fire; blocks break only if the setting says so.
    Blast(Blast),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blast {
    pub at: V3,
    pub power: f64,
}

/// A projectile. To save: `pos`, `vel`, `yaw`, `pitch`, `origin`, `by_player`, `critical`, `stuck`,
/// `shake` and `been_in_ground`. A flail's ball is never saved.
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub kind: Kind,
    /// Shot by a player who may have it back; false for a dispenser's, a creative player's bolt
    /// or dart, and any dynamite.
    pub by_player: bool,
    pub pos: V3,
    pub vel: V3,
    /// In degrees; yaw is `atan2(x, z)` of the motion, pitch is up.
    pub yaw: f64,
    pub pitch: f64,
    /// Where it was fired; a pellet's damage counts from here.
    pub origin: V3,
    /// A javelin thrown in a fall, or a powered cannon's ball: 2 crit particles a tick in the air.
    pub critical: bool,
    pub stuck: bool,
    pub shake: u32,
    /// Has touched ground or water.
    pub been_in_ground: bool,
    pub air_ticks: u32,
    pub ground_ticks: u32,
    whir: u32,
}

impl Shot {
    /// Launches along `dir`, which need not be of length 1.
    pub fn launch(
        kind: Kind,
        by_player: bool,
        pos: V3,
        dir: V3,
        (speed, spread): (f64, f64),
        rng: &mut XorShift64,
    ) -> Self {
        let long = length(dir).max(f64::MIN_POSITIVE);
        let vel = dir.map(|axis| (axis / long + gaussian(rng) * 0.0075 * spread) * speed);
        let (yaw, pitch) = heading(vel);
        Self {
            kind,
            by_player: by_player && kind != Kind::Dynamite,
            pos,
            vel,
            yaw,
            pitch,
            origin: pos,
            critical: false,
            stuck: false,
            shake: 0,
            been_in_ground: false,
            air_ticks: 0,
            ground_ticks: 0,
            whir: 0,
        }
    }

    /// From the hand of someone with eyes at `eye`; for `draw` see [`Kind::thrown`].
    pub fn thrown(
        kind: Kind,
        by_player: bool,
        eye: V3,
        (yaw, pitch): (f64, f64),
        draw: f64,
        rng: &mut XorShift64,
    ) -> Self {
        let below_eye = if kind == Kind::Flail { 0.4 } else { 0.1 };
        let pos = beside([eye[0], eye[1] - below_eye, eye[2]], yaw);
        let dir = look(yaw, pitch);
        Self::launch(kind, by_player, pos, dir, kind.thrown(draw), rng)
    }

    /// From a dispenser that faces `(x, z)`; None for what it does not shoot.
    pub fn dispensed(
        kind: Kind,
        pos: V3,
        (x, z): (f64, f64),
        rng: &mut XorShift64,
    ) -> Option<Self> {
        let (speed, spread, up) = kind.dispensed()?;
        Some(Self::launch(
            kind,
            false,
            pos,
            [x, up, z],
            (speed, spread),
            rng,
        ))
    }

    pub fn speed(&self) -> f64 {
        length(self.vel)
    }

    /// Starts a tick. `same`: the block it last hit is still there, in the same state.
    /// `inside`: that block's shape has `pos` in it.
    pub fn begin_tick(&mut self, same: bool, inside: bool, rng: &mut XorShift64) -> Step {
        self.stuck |= inside;
        self.shake = self.shake.saturating_sub(1);
        if !self.stuck {
            self.air_ticks += 1;
            return Step::Fly;
        }
        if !same {
            self.stuck = false;
            self.vel = self.vel.map(|axis| axis * unit(rng) * 0.2);
            self.ground_ticks = 0;
            self.air_ticks = 0;
            return Step::Loose;
        }
        self.ground_ticks += 1;
        if self.ground_ticks >= if self.by_player { 200 } else { 800 } {
            Step::Gone
        } else {
            Step::Rest
        }
    }

    /// Whether it may hit the one who shot it by now; a flail's ball never does.
    pub fn can_hit_shooter(&self) -> bool {
        self.kind != Kind::Flail && self.air_ticks >= 5
    }

    /// It met a block at `point`. Call [`end_tick`](Self::end_tick) after it, but not on a blast.
    pub fn hit_ground(
        &mut self,
        point: V3,
        side: Side,
        surface: Surface,
        in_water: bool,
        rng: &mut XorShift64,
    ) -> Landing {
        let way = sub(point, self.pos);
        let long = length(way);
        let back = if long > 0.0 {
            way.map(|axis| axis / long * -SHORT_OF_HIT)
        } else {
            [0.0; 3]
        };
        if matches!(self.kind, Kind::Bullet | Kind::Pellet) && surface != Surface::Other {
            if surface == Surface::Stone {
                self.vel = self.vel.map(|axis| axis * (0.5 - unit(rng)));
            } else {
                self.pos = add_scaled(point, back, 1.0);
                let axis = match side {
                    Side::EastWest => 0,
                    Side::Top | Side::Bottom => 1,
                    Side::NorthSouth => 2,
                };
                self.vel[axis] = -self.vel[axis];
                self.vel = self.vel.map(|axis| axis * 0.6);
            }
            return Landing::Ricochet(Sound {
                event: "minecraft:block.note_block.hat",
                volume: 2.0,
                pitch: unit(rng) * 0.4 + 0.4,
            });
        }

        // The rest of the tick's motion then ends just short of the point.
        self.pos = add_scaled(self.pos, back, 1.0);
        self.vel = way;
        if self.kind == Kind::Dynamite {
            self.vel[0] *= -0.2;
            self.vel[2] *= -0.2;
            if side != Side::Top {
                return Landing::Bounced(fizz(rng));
            }
        }
        if self.kind == Kind::CannonBall && !in_water {
            let power = if self.critical {
                BLAST_POWERED_BALL
            } else {
                BLAST_BALL
            };
            return Landing::Blast(Blast {
                at: self.pos,
                power,
            });
        }
        self.stuck = true;
        self.been_in_ground = true;
        self.shake = self.kind.shake();
        if self.kind != Kind::CannonBall {
            self.critical = false;
        }
        Landing::Stuck
    }

    /// Bounces back off a target that refused the hit.
    pub fn bounce_back(&mut self) {
        let factor = if self.kind == Kind::Flail { -0.8 } else { -0.1 };
        self.vel = self.vel.map(|axis| axis * factor);
        self.yaw += 180.0;
        self.air_ticks = 0;
    }

    /// Moves on and slows down; false when it is used up (a pellet after 5 ticks). In water the
    /// hooks also leave 4 bubbles.
    pub fn end_tick(&mut self, in_water: bool) -> bool {
        self.pos = add_scaled(self.pos, self.vel, 1.0);
        if self.kind.aims(self.been_in_ground) {
            let (yaw, pitch) = heading(self.vel);
            self.yaw = turn(self.yaw, yaw);
            self.pitch = turn(self.pitch, pitch);
        }
        let gravity = self.kind.gravity(self.speed());
        self.been_in_ground |= in_water;
        let drag = if in_water { 0.8 } else { self.kind.drag() };
        self.vel = self.vel.map(|axis| axis * drag);
        self.vel[1] -= gravity;
        self.kind != Kind::Pellet || self.air_ticks < 5
    }

    /// A knife's and dynamite's spin, once at the end of every tick; the sound is a knife's whir.
    pub fn spin(&mut self, rng: &mut XorShift64) -> Option<Sound> {
        let in_air = !self.stuck && !self.been_in_ground;
        match self.kind {
            Kind::Dynamite => {
                self.pitch = if in_air { self.pitch - 50.0 } else { 180.0 };
                None
            }
            Kind::Knife if in_air => {
                self.pitch -= 70.0;
                self.whir += 1;
                (self.whir >= 4 && (self.whir - 4).is_multiple_of(3)).then(|| Sound {
                    event: "minecraft:entity.arrow.shoot",
                    volume: 0.6,
                    pitch: 1.0 / (unit(rng) * 0.2 + 0.6 + f64::from(self.air_ticks) / 15.0),
                })
            }
            _ => None,
        }
    }

    /// Where a fast bullet leaves puffs, or a cannon ball smoke, at the end of a tick.
    pub fn trail(&self) -> Vec<V3> {
        let (above, pieces) = match self.kind {
            Kind::Bullet if !self.stuck => (2.0, 16),
            Kind::CannonBall => (1.0, 8),
            _ => return Vec::new(),
        };
        if self.speed() <= above {
            return Vec::new();
        }
        (1..pieces)
            .map(|i| add_scaled(self.pos, self.vel, f64::from(i) / f64::from(pieces)))
            .collect()
    }

    /// Whether a player who touches it gets its item (if he has room).
    pub fn can_be_picked_up(&self) -> bool {
        self.stuck && self.shake == 0 && self.by_player && self.kind.gives_item()
    }
}

/// Dynamite's fuse. To save: both fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuse {
    pub ticks: u32,
    /// Put out by water, for good: a dud that lies until its time in the ground is up.
    pub out: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FuseTick {
    /// One smoke.
    Burns,
    /// Water put it out: the sound and 8 puffs.
    GoesOut(Sound),
    Dud,
    /// Remove it, no fire; blocks break only if the setting says so.
    Blast(Blast),
}

impl Fuse {
    /// Dynamite in the hand goes out, unexploded, with this many ticks left.
    pub const GOES_OUT_IN_HAND_AT: u32 = 5;

    /// Lit in a hand: 60 to 69 ticks.
    pub fn lit(rng: &mut XorShift64) -> Self {
        Self::of(60 + (rng.next_u64() % 10) as u32)
    }

    /// From a dispenser: 20 to 49 ticks.
    pub fn dispensed(rng: &mut XorShift64) -> Self {
        Self::of(20 + (rng.next_u64() % 30) as u32)
    }

    /// With the ticks left of the thrown item.
    pub fn of(ticks: u32) -> Self {
        Self { ticks, out: false }
    }

    /// Burns for a tick, stuck or not; `at` is where the dynamite is at the end of the tick.
    pub fn tick(&mut self, at: V3, in_water: bool, rng: &mut XorShift64) -> FuseTick {
        self.ticks = self.ticks.saturating_sub(1);
        if self.out {
            return FuseTick::Dud;
        }
        if in_water {
            self.out = true;
            return FuseTick::GoesOut(fizz(rng));
        }
        if self.ticks == 0 {
            return FuseTick::Blast(Blast {
                at,
                power: BLAST_DYNAMITE,
            });
        }
        FuseTick::Burns
    }
}

pub(crate) fn fizz(rng: &mut XorShift64) -> Sound {
    Sound {
        event: "minecraft:entity.generic.extinguish_fire",
        volume: 1.0,
        pitch: 1.2 / (unit(rng) * 0.2 + 0.9),
    }
}

/// 0.16 to the shooter's right.
pub(crate) fn beside(pos: V3, yaw: f64) -> V3 {
    let yaw = yaw.to_radians();
    [pos[0] - yaw.cos() * 0.16, pos[1], pos[2] - yaw.sin() * 0.16]
}

fn heading(vel: V3) -> (f64, f64) {
    (
        vel[0].atan2(vel[2]).to_degrees(),
        vel[1].atan2(vel[0].hypot(vel[2])).to_degrees(),
    )
}

/// A fifth of the shorter way from one angle to another.
fn turn(from: f64, to: f64) -> f64 {
    from + ((to - from + 180.0).rem_euclid(360.0) - 180.0) * 0.2
}

/// A normally distributed number (Box-Muller).
fn gaussian(rng: &mut XorShift64) -> f64 {
    let radius = (-2.0 * (1.0 - unit(rng)).ln()).sqrt();
    radius * (std::f64::consts::TAU * unit(rng)).cos()
}
