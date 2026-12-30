use std::collections::HashSet;

use super::{hurt_bodies, length, minus, Act, Blast, Cell, Flow, Pos, World};

const BEDROCK: &str = "minecraft:bedrock";

const OBSIDIAN: &str = "minecraft:obsidian";

const STEPS: usize = 63;

const RAYS: usize = 2 * STEPS * STEPS;

const PER_CALL: usize = 800;

const RANGE: f64 = 20.0;

const LOSS: f32 = 2.25;

const READS_PER_RAY: u32 = 21;

const LAST_CALL: i32 = 40;

const DAMAGE_RADIUS: f64 = 20.0;
const DAMAGE_POWER: f64 = 150_000.0;

fn direction(index: usize) -> [f64; 3] {
    let steps = STEPS as f64;
    let phi = std::f64::consts::TAU / steps * (index / STEPS) as f64;
    let theta = std::f64::consts::PI / steps * (index % STEPS) as f64;
    [
        theta.sin() * phi.cos(),
        theta.cos(),
        theta.sin() * phi.sin(),
    ]
}

fn cost(cell: &Cell) -> Option<f32> {
    if cell.id == BEDROCK {
        None
    } else if cell.fluid {
        Some(1.0)
    } else if cell.id == OBSIDIAN {
        Some(80.0)
    } else {
        Some(cell.resistance * 5.0)
    }
}

fn sound(w: &mut World<'_>, name: &'static str, volume: f32) {
    let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7;
    w.acts.push(Act::Sound {
        name,
        at: w.center,
        volume,
        pitch: pitch as f32,
    });
}

#[derive(Debug, Default)]
pub struct Thermobaric {
    ray: usize,

    reached: Vec<Pos>,

    seen: HashSet<Pos>,

    swept: usize,
}

impl Thermobaric {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn march(&mut self, w: &mut World<'_>, index: usize) {
        let d = direction(index);
        let mut power = 150.0 - 150.0 * w.ground.random() as f32 / 2.0;
        let mut p = w.center;
        while power > 0.0 && length(minus(p, w.center)) <= RANGE {
            let pos = p.map(|k| k.floor() as i32);
            w.budget.cells = w.budget.cells.saturating_sub(1);
            let Some(cell) = w.ground.block(pos) else {
                break;
            };
            if !cell.air {
                let Some(c) = cost(&cell) else {
                    break;
                };
                power -= c;
                if power > 0.0 && self.seen.insert(pos) {
                    self.reached.push(pos);
                }
            }
            p = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            power -= LOSS;
        }
    }

    fn rays(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        let last = (PER_CALL * (call.max(0) as usize + 1)).min(RAYS - 1);
        while self.ray <= last {
            if w.budget.cells < READS_PER_RAY {
                return Flow::Pause;
            }
            self.march(w, self.ray);
            self.ray += 1;
        }
        if last < RAYS - 1 {
            self.ray = last;
        }
        Flow::Again
    }

    fn sweep(&mut self, w: &mut World<'_>) -> Flow {
        while self.swept < self.reached.len() {
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            let pos = self.reached[self.swept];
            if let Some(cell) = w.ground.block(pos) {
                if !cell.air {
                    if w.budget.blocks == 0 {
                        return Flow::Pause;
                    }
                    w.budget.blocks -= 1;
                    w.acts.push(Act::Remove {
                        pos,
                        drops: 0.0,
                        drop_first: false,
                    });
                }
            }
            w.budget.cells -= 1;
            self.swept += 1;
        }
        Flow::Again
    }
}

impl Blast for Thermobaric {
    fn start(&mut self, w: &mut World<'_>) {
        hurt_bodies(w, DAMAGE_RADIUS, DAMAGE_POWER, true);
        sound(w, "rustbm:explosion", 7.0);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.rays(w, call) == Flow::Pause {
            return Flow::Pause;
        }
        if call < LAST_CALL {
            sound(w, "rustbm:redmatter", 4.0);
            return Flow::Again;
        }
        match self.sweep(w) {
            Flow::Pause => Flow::Pause,
            _ => Flow::Done,
        }
    }

    fn end(&mut self, w: &mut World<'_>) {
        hurt_bodies(w, DAMAGE_RADIUS, DAMAGE_POWER, true);
        sound(w, "rustbm:explosion", 10.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

    struct Stone;

    impl Ground for Stone {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(Cell {
                id: "minecraft:stone".into(),
                resistance: 6.0,
                hardness: 1.5,
                solid: true,
                fluid: false,
                air: false,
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

    fn run(mut ground: impl Ground) -> (Vec<Flow>, Vec<Act>) {
        let mut acts = Vec::new();
        let mut blast = Thermobaric::new();
        let mut flows = Vec::new();
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        blast.start(&mut w);
        for call in 0..=40 {
            loop {
                let mut budget = Budget::default();
                let mut w = World {
                    center: [0.0, 64.0, 0.0],
                    ground: &mut ground,
                    bodies: &[],
                    acts: &mut acts,
                    budget: &mut budget,
                };
                let flow = blast.step(&mut w, call);
                if flow != Flow::Pause {
                    flows.push(flow);
                    break;
                }
            }
        }
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        blast.end(&mut w);
        (flows, acts)
    }

    #[test]
    fn forty_calls_then_done_with_one_sound_each() {
        let air = Cell {
            id: "minecraft:air".into(),
            resistance: 0.0,
            hardness: 0.0,
            solid: false,
            fluid: false,
            air: true,
        };
        struct Air(Cell);
        impl Ground for Air {
            fn block(&self, _pos: Pos) -> Option<Cell> {
                Some(self.0.clone())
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
        let (flows, acts) = run(Air(air));
        assert_eq!(flows.len(), 41);
        assert!(flows[..40].iter().all(|f| *f == Flow::Again));
        assert_eq!(flows[40], Flow::Done);
        let redmatter = acts
            .iter()
            .filter(|a| {
                matches!(
                    a,
                    Act::Sound {
                        name: "rustbm:redmatter",
                        ..
                    }
                )
            })
            .count();
        assert_eq!(redmatter, 40);
    }

    #[test]
    fn rays_reach_stone_and_the_sweep_breaks_it() {
        assert_eq!(RAYS, 7938);
        let (_, acts) = run(Stone);
        assert!(acts.iter().any(|a| matches!(a, Act::Remove { .. })));
    }
}
