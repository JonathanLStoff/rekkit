use super::{Act, Blast, Flow, Pos, World};

pub const RADIUS: i32 = 50;

const SOUND: &str = "rustbm:emp";

const VOLUME: f32 = 4.0;

const PITCH: f64 = 0.7;

const SMOKE: &str = "minecraft:large_smoke";

fn play(w: &mut World<'_>) {
    let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * PITCH;
    w.acts.push(Act::Sound {
        name: SOUND,
        at: w.center,
        volume: VOLUME,
        pitch: pitch as f32,
    });
}

fn offset(i: usize, radius: i32) -> [i32; 3] {
    let span = span(radius);
    [
        (i / (span * span)) as i32 - radius,
        ((i / span) % span) as i32 - radius,
        (i % span) as i32 - radius,
    ]
}

fn span(radius: i32) -> usize {
    2 * radius.unsigned_abs() as usize
}

fn in_sphere(o: [i32; 3], radius: i32) -> bool {
    o.iter().map(|k| k * k).sum::<i32>() <= radius * radius
}

#[derive(Debug)]
pub struct EmpSignal {
    radius: i32,
}

impl EmpSignal {
    #[must_use]
    pub fn new(radius: i32) -> Self {
        Self { radius }
    }
}

impl Blast for EmpSignal {
    fn reach(&self) -> f64 {
        f64::from(self.radius) + 2.0
    }

    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        w.acts.push(Act::EmpMissiles {
            centre: w.center,
            radius: f64::from(self.radius),
        });
        for body in w.bodies {
            if body.touches(w.center, f64::from(self.radius)) {
                w.acts.push(Act::EmpBody { body: body.id });
            }
        }
        play(w);
        Flow::Done
    }
}

#[derive(Debug)]
pub struct EmpWave {
    radius: i32,

    cursor: usize,
}

impl EmpWave {
    #[must_use]
    pub fn new(radius: i32) -> Self {
        Self { radius, cursor: 0 }
    }

    fn scan(&mut self, w: &mut World<'_>) -> Flow {
        let c = w.center;
        let centre: Pos = c.map(|k| k.floor() as i32);
        while self.cursor < span(self.radius).pow(3) {
            let o = offset(self.cursor, self.radius);
            if !in_sphere(o, self.radius) {
                self.cursor += 1;
                continue;
            }
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let pos = [centre[0] + o[0], centre[1] + o[1], centre[2] + o[2]];
            let Some(cell) = w.ground.block(pos) else {
                self.cursor += 1;
                continue;
            };

            if (c[0] + f64::from(o[1]) + 0.5).floor() as i32 == centre[1] {
                w.acts.push(Act::Particles {
                    name: SMOKE,
                    at: std::array::from_fn(|k| c[k] + f64::from(o[k])),
                    motion: [0.0; 3],
                });
            }

            if !cell.air && !cell.id.starts_with("minecraft:") {
                w.acts.push(Act::Drain { pos });
            }
            self.cursor += 1;
        }
        Flow::Again
    }
}

impl Blast for EmpWave {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        if self.scan(w) == Flow::Pause {
            return Flow::Pause;
        }
        play(w);
        Flow::Done
    }
}

#[derive(Debug)]
pub struct Emp {
    signal: EmpSignal,
    wave: EmpWave,

    signalled: bool,
}

impl Emp {
    #[must_use]
    pub fn new() -> Self {
        Self {
            signal: EmpSignal::new(RADIUS),
            wave: EmpWave::new(RADIUS),
            signalled: false,
        }
    }
}

impl Default for Emp {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Emp {
    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if !self.signalled {
            let _ = self.signal.step(w, call);
            self.signalled = true;
        }
        self.wave.step(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Cell, Ground};

    struct Air;

    impl Ground for Air {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(Cell {
                id: "minecraft:air".into(),
                resistance: 0.0,
                hardness: 0.0,
                solid: false,
                fluid: false,
                air: true,
            })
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

    #[test]
    fn emp_plays_two_sounds_and_drains_nothing_in_air() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut blast = Emp::new();
        loop {
            let mut budget = Budget::default();
            let mut w = World {
                center: [0.0, 64.0, 0.0],
                ground: &mut ground,
                bodies: &[],
                acts: &mut acts,
                budget: &mut budget,
            };
            if blast.step(&mut w, 0) != Flow::Pause {
                break;
            }
        }
        let sounds = acts
            .iter()
            .filter(|a| matches!(a, Act::Sound { .. }))
            .count();
        let drains = acts
            .iter()
            .filter(|a| matches!(a, Act::Drain { .. }))
            .count();
        assert_eq!((sounds, drains), (2, 0));
    }
}
