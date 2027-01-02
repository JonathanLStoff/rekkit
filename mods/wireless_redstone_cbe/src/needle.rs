use crate::ether::Source;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    NoSignal,
    Chaos,
    Bearing(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Needle {
    pub angle: f64,
    pub velocity: f64,
}

impl Default for Needle {
    fn default() -> Self {
        Self {
            angle: -1.0,
            velocity: 0.0,
        }
    }
}

fn wrap(x: f64) -> f64 {
    (x + PI).rem_euclid(TAU) - PI
}

pub fn reading(me: u128, player: [f64; 3], yaw_deg: f64, sources: &[Source]) -> Reading {
    if sources.is_empty() {
        return Reading::NoSignal;
    }
    if sources.iter().any(|s| s.owner == Some(me)) {
        return Reading::Chaos;
    }
    let mut v = [0.0f64; 3];
    for s in sources {
        let d = [0, 1, 2].map(|i| s.pos[i] - player[i]);
        let r2 = d.iter().map(|c| c * c).sum::<f64>();
        if r2 <= 1e-18 {
            return Reading::Chaos;
        }
        for i in 0..3 {
            v[i] += d[i] / r2;
        }
    }
    if v.iter().all(|c| c.abs() < 1e-12) {
        return Reading::Chaos;
    }
    Reading::Bearing((yaw_deg.to_radians() + PI) - (-v[0]).atan2(v[2]))
}

pub fn target(reading: Reading, rng: &mut dyn FnMut() -> f64) -> f64 {
    match reading {
        Reading::NoSignal => -1.0,
        Reading::Chaos => rng() * TAU,
        Reading::Bearing(angle) => angle,
    }
}

impl Needle {
    pub fn step(&mut self, target: f64) {
        let diff = wrap(target - self.angle);
        self.velocity += diff.clamp(-1.0, 1.0) * 0.1;
        self.velocity *= 0.8;
        self.angle += self.velocity;
    }

    pub fn rest(&mut self) {
        self.step(self.angle);
    }
}

pub fn picture(angle: f64) -> u8 {
    ((angle.rem_euclid(TAU) / TAU * 32.0).round() as u32 % 32) as u8
}
