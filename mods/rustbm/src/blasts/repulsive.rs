use super::{length, minus, usual_cost, Act, Blast, Flow, Shell, World};

pub(super) const PUSH_RADIUS: f64 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Cast,

    Sweep,
}

#[derive(Debug)]
pub struct Shove {
    shell: Shell,
    phase: Phase,
    pulled: bool,
}

impl Shove {
    #[must_use]
    pub fn new(pulled: bool) -> Self {
        Self {
            shell: Shell::new(16, 2.0, usual_cost),
            phase: Phase::Cast,
            pulled,
        }
    }

    fn explode(&self, w: &mut World<'_>) {
        let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7;
        w.acts.push(Act::Sound {
            name: "entity.generic.explode",
            at: w.center,
            volume: 4.0,
            pitch: pitch as f32,
        });
        shove(w, PUSH_RADIUS, self.pulled);
    }
}

impl Blast for Shove {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        if self.phase == Phase::Cast {
            if self.shell.cast(w) == Flow::Pause {
                return Flow::Pause;
            }
            self.phase = Phase::Sweep;
            self.explode(w);
        }
        match self.shell.sweep(w, false) {
            Flow::Pause => Flow::Pause,
            _ => Flow::Done,
        }
    }
}

pub(super) fn shove(w: &mut World<'_>, radius: f64, pulled: bool) {
    let c = w.center;
    for body in w.bodies {
        let offset = minus(body.pos, c);
        let d = length(offset);
        let ratio = d / radius;
        if ratio > 1.0 || d == 0.0 {
            continue;
        }
        let (sign, modifier) = if pulled {
            (-1.0, ratio * 4.0)
        } else {
            (1.0, (1.0 - ratio) * 3.0)
        };
        w.acts.push(Act::Push {
            body: body.id,
            motion: offset.map(|k| sign * (k / d * modifier)),
        });
    }
}

#[derive(Debug)]
pub struct Repulsive(Shove);

impl Repulsive {
    #[must_use]
    pub fn new() -> Self {
        Self(Shove::new(false))
    }
}

impl Default for Repulsive {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Repulsive {
    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.0.step(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Body, Class, Ground, Pos};

    struct Empty;

    impl Ground for Empty {
        fn block(&self, _pos: Pos) -> Option<crate::blasts::Cell> {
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

    fn body_at(id: u32, pos: [f64; 3]) -> Body {
        Body {
            id,
            pos,
            size: [0.6, 1.8, 0.6],
            kind: "minecraft:zombie".into(),
            class: Class::Other,
            creative: false,
            living: true,
        }
    }

    #[test]
    fn pushes_out_by_one_and_a_half_at_ten_blocks() {
        let bodies = [body_at(1, [10.0, 64.0, 0.0])];
        let mut ground = Empty;
        let mut acts = Vec::new();
        let mut budget = crate::blasts::Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        shove(&mut w, PUSH_RADIUS, false);
        assert_eq!(
            acts,
            vec![Act::Push {
                body: 1,
                motion: [1.5, 0.0, 0.0]
            }]
        );
    }

    #[test]
    fn leaves_bodies_beyond_the_reach_alone() {
        let bodies = [body_at(1, [21.0, 64.0, 0.0])];
        let mut ground = Empty;
        let mut acts = Vec::new();
        let mut budget = crate::blasts::Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        shove(&mut w, PUSH_RADIUS, false);
        assert!(acts.is_empty());
    }
}
