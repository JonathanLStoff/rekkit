use std::f64::consts::TAU;

use crate::blasts::{Act, Blast, Flow, Ground, World};

const NUDGE: f64 = 0.16;

const DROP: f64 = 0.1;

const GRENADE_LIFT: f64 = 0.5;

const NOISE: f64 = 0.0075;

#[derive(Debug)]
pub struct Spray {
    grid: u32,
    anvil: bool,

    explosive: bool,
    grenade: bool,

    next: u32,
    speed: f64,
    spread: f64,
}

impl Spray {
    #[must_use]
    pub fn new(base: u32, anvil: bool, explosive: bool, grenade: bool) -> Self {
        Self {
            grid: if grenade { base / 2 } else { base },
            anvil,
            explosive,
            grenade,
            next: 0,
            speed: 0.5,
            spread: 1.0,
        }
    }

    #[must_use]
    pub fn launched(self, speed: f64, spread: f64) -> Self {
        Self {
            speed,
            spread,
            ..self
        }
    }

    pub fn throw(&mut self, w: &mut World<'_>) -> Flow {
        let total = self.grid * self.grid;
        while self.next < total {
            if w.budget.blocks == 0 {
                return Flow::Pause;
            }
            w.budget.blocks -= 1;
            let act = self.fragment(w.center, w.ground);
            w.acts.push(act);
            self.next += 1;
        }
        Flow::Done
    }

    fn fragment(&self, center: [f64; 3], ground: &mut dyn Ground) -> Act {
        let step = f64::from(360 / self.grid);
        let yaw = (step * f64::from(self.next / self.grid)).to_radians();
        let pitch = (step * f64::from(self.next % self.grid)).to_radians();
        let (sin_yaw, cos_yaw) = yaw.sin_cos();
        let (sin_pitch, cos_pitch) = pitch.sin_cos();
        let lift = if self.grenade { GRENADE_LIFT } else { 0.0 };
        let at = [
            center[0] - cos_yaw * NUDGE,
            center[1] + lift - DROP,
            center[2] - sin_yaw * NUDGE,
        ];
        let dir = [-sin_yaw * cos_pitch, -sin_pitch, cos_yaw * cos_pitch];
        let scale = [ground.random(), ground.random(), ground.random()];
        let raw = [dir[0] * scale[0], dir[1] * scale[1], dir[2] * scale[2]];
        let speed = self.speed + 0.7 * ground.random();
        Act::Fragment {
            at,
            motion: heading(raw, speed, self.spread, ground),
            anvil: self.anvil,
            burning: !self.anvil,
            explosive: self.explosive,
        }
    }
}

fn heading(v: [f64; 3], speed: f64, spread: f64, ground: &mut dyn Ground) -> [f64; 3] {
    let len = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    let mut out = v;
    if len > 0.0 {
        for c in &mut out {
            *c /= len;
        }
    }
    for c in &mut out {
        *c = (*c + gaussian(ground) * NOISE * spread) * speed;
    }
    out
}

fn gaussian(ground: &mut dyn Ground) -> f64 {
    let u = ground.random().max(f64::MIN_POSITIVE);
    let v = ground.random();
    (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
}

#[derive(Debug)]
pub struct Shrapnel {
    spray: Spray,
}

impl Shrapnel {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            spray: Spray::new(30, false, false, grenade),
        }
    }
}

impl Blast for Shrapnel {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        self.spray.throw(w)
    }
}

#[cfg(test)]
pub(super) mod testing {
    use crate::blasts::{Act, Blast, Budget, Cell, Flow, Ground, Pos, World};

    pub struct Flat;

    impl Ground for Flat {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            None
        }

        fn random(&mut self) -> f64 {
            0.5
        }

        fn exposure(&self, _body: u32) -> f64 {
            1.0
        }

        fn height(&self) -> (i32, i32) {
            (-64, 320)
        }
    }

    pub fn fire(blast: &mut dyn Blast, blocks: u32) -> Vec<Act> {
        let mut ground = Flat;
        let mut acts = Vec::new();
        for _ in 0..1000 {
            let mut budget = Budget { cells: 0, blocks };
            let flow = {
                let mut w = World {
                    center: [0.0, 64.0, 0.0],
                    ground: &mut ground,
                    bodies: &[],
                    acts: &mut acts,
                    budget: &mut budget,
                };
                blast.step(&mut w, 0)
            };
            if flow != Flow::Pause {
                return acts;
            }
        }
        panic!("the spray never finished");
    }
}

#[cfg(test)]
mod tests {
    use super::testing::fire;
    use super::*;

    #[test]
    fn grid_is_900_and_halved_for_a_grenade() {
        assert_eq!(fire(&mut Shrapnel::new(false), 4000).len(), 900);
        assert_eq!(fire(&mut Shrapnel::new(true), 4000).len(), 225);
    }

    #[test]
    fn a_pause_resumes_without_losing_or_repeating_fragments() {
        assert_eq!(fire(&mut Shrapnel::new(false), 100).len(), 900);
    }
}
