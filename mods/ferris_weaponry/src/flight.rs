use crate::{add_scaled, length, look, sub, unit, Sound, V3};
use rekkit_core::util::XorShift64;

pub const BOX: f64 = 0.5;

pub const SEARCH_GROW: f64 = 1.0;

pub const TARGET_GROW: f64 = 0.3;

const BLAST_DYNAMITE: f64 = 2.0;
const BLAST_BALL: f64 = 2.5;
const BLAST_POWERED_BALL: f64 = 5.0;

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

    pub fn shake(self) -> u32 {
        match self {
            Self::Spear | Self::Javelin => 10,
            Self::Bolt | Self::Dart | Self::Knife => 4,
            Self::CannonBall => 7,
            _ => 0,
        }
    }

    pub fn aims(self, been_in_ground: bool) -> bool {
        match self {
            Self::Bullet | Self::Pellet | Self::Dynamite => false,
            Self::Knife => been_in_ground,
            _ => true,
        }
    }

    fn gives_item(self) -> bool {
        !matches!(
            self,
            Self::Bullet | Self::Pellet | Self::Flail | Self::Dynamite
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Fly,

    Rest,

    Loose,

    Gone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Stone,
    Iron,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    NorthSouth,
    EastWest,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Landing {
    Stuck,

    Ricochet(Sound),

    Bounced(Sound),

    Blast(Blast),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blast {
    pub at: V3,
    pub power: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub kind: Kind,

    pub by_player: bool,
    pub pos: V3,
    pub vel: V3,

    pub yaw: f64,
    pub pitch: f64,

    pub origin: V3,

    pub critical: bool,
    pub stuck: bool,
    pub shake: u32,

    pub been_in_ground: bool,
    pub air_ticks: u32,
    pub ground_ticks: u32,
    whir: u32,
}

impl Shot {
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

    pub fn speed(&self) -> f64 {
        length(self.vel)
    }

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

    pub fn can_hit_shooter(&self) -> bool {
        self.kind != Kind::Flail && self.air_ticks >= 5
    }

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

    pub fn bounce_back(&mut self) {
        let factor = if self.kind == Kind::Flail { -0.8 } else { -0.1 };
        self.vel = self.vel.map(|axis| axis * factor);
        self.yaw += 180.0;
        self.air_ticks = 0;
    }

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

    pub fn can_be_picked_up(&self) -> bool {
        self.stuck && self.shake == 0 && self.by_player && self.kind.gives_item()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuse {
    pub ticks: u32,

    pub out: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FuseTick {
    Burns,

    GoesOut(Sound),
    Dud,

    Blast(Blast),
}

impl Fuse {
    pub const GOES_OUT_IN_HAND_AT: u32 = 5;

    pub fn lit(rng: &mut XorShift64) -> Self {
        Self::of(60 + (rng.next_u64() % 10) as u32)
    }

    pub fn dispensed(rng: &mut XorShift64) -> Self {
        Self::of(20 + (rng.next_u64() % 30) as u32)
    }

    pub fn of(ticks: u32) -> Self {
        Self { ticks, out: false }
    }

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

fn turn(from: f64, to: f64) -> f64 {
    from + ((to - from + 180.0).rem_euclid(360.0) - 180.0) * 0.2
}

fn gaussian(rng: &mut XorShift64) -> f64 {
    let radius = (-2.0 * (1.0 - unit(rng)).ln()).sqrt();
    radius * (std::f64::consts::TAU * unit(rng)).cos()
}
