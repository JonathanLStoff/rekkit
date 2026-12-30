use super::{hurt_bodies, usual_cost, Act, Blast, Cell, Flow, Pos, Shell, World};

const LAYERS: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Check,

    Cast,

    Sweep,
}

#[derive(Debug)]
pub struct Breaching {
    step: Pos,

    cap: f32,
    started: bool,
    phase: Phase,

    layer: u32,

    target: [f64; 3],
    shell: Shell,
}

impl Breaching {
    #[must_use]
    pub fn new(step: Pos, cap: f32) -> Self {
        Self {
            step,
            cap,
            started: false,
            phase: Phase::Check,
            layer: 0,
            target: [0.0; 3],
            shell: Shell::new(16, 2.0, usual_cost),
        }
    }

    fn drillable(&self, cell: &Cell) -> bool {
        cell.air || cell.resistance <= self.cap
    }
}

impl Blast for Breaching {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        if !self.started {
            self.started = true;
            self.target = w.center;
            let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7;
            w.acts.push(Act::Sound {
                name: "entity.generic.explode",
                at: w.center,
                volume: 5.0,
                pitch: pitch as f32,
            });
        }
        loop {
            match self.phase {
                Phase::Check => {
                    if self.layer >= LAYERS {
                        return Flow::Done;
                    }
                    if w.budget.cells == 0 {
                        return Flow::Pause;
                    }
                    w.budget.cells -= 1;
                    let pos = self.target.map(|v| v.floor() as i32);
                    let Some(cell) = w.ground.block(pos) else {
                        return Flow::Done;
                    };
                    if !self.drillable(&cell) {
                        return Flow::Done;
                    }
                    self.shell = Shell::new(16, 2.0, usual_cost);
                    self.phase = Phase::Cast;
                }
                Phase::Cast => {
                    let mut layer = at(w, self.target);
                    if self.shell.cast(&mut layer) == Flow::Pause {
                        return Flow::Pause;
                    }
                    hurt_bodies(&mut layer, 2.0, 3.5, false);
                    self.phase = Phase::Sweep;
                }
                Phase::Sweep => {
                    let mut layer = at(w, self.target);
                    if self.shell.sweep(&mut layer, true) == Flow::Pause {
                        return Flow::Pause;
                    }
                    self.layer += 1;
                    for (t, s) in self.target.iter_mut().zip(self.step) {
                        *t += f64::from(s);
                    }
                    self.phase = Phase::Check;

                    return Flow::Pause;
                }
            }
        }
    }
}

fn at<'b>(w: &'b mut World<'_>, center: [f64; 3]) -> World<'b> {
    World {
        center,
        ground: &mut *w.ground,
        bodies: w.bodies,
        acts: &mut *w.acts,
        budget: &mut *w.budget,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

    struct Column {
        top: i32,
    }

    impl Ground for Column {
        fn block(&self, pos: Pos) -> Option<Cell> {
            let stone = pos[1] >= self.top;
            Some(Cell {
                id: if stone {
                    "minecraft:stone"
                } else {
                    "minecraft:air"
                }
                .into(),
                resistance: if stone { 6.0 } else { 0.0 },
                hardness: 1.5,
                solid: stone,
                fluid: false,
                air: !stone,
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
    fn digs_up_to_the_first_block_over_the_cap() {
        let mut ground = Column { top: 60 };
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut blast = Breaching::new([0, 1, 0], 3.0);
        let mut flow = Flow::Pause;
        for _ in 0..200 {
            let mut w = World {
                center: [0.5, 56.5, 0.5],
                ground: &mut ground,
                bodies: &[],
                acts: &mut acts,
                budget: &mut budget,
            };
            flow = blast.step(&mut w, 0);
            if flow != Flow::Pause {
                break;
            }
            budget = Budget::default();
        }
        assert_eq!(flow, Flow::Done);
        assert_eq!(blast.layer, 4);
    }
}
