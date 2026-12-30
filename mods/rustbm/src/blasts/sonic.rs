use super::{usual_cost, Act, Blast, Cell, Class, Flow, Pos, Shell, World};

const BEDROCK: &str = "minecraft:bedrock";

const OBSIDIAN: &str = "minecraft:obsidian";

const AIR: &str = "minecraft:air";

const GRAVITY: f32 = 0.045;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers {
    pub side: usize,

    pub power: f32,

    pub radius: f64,

    pub spawn: f64,

    pub lift: f64,

    pub sound: &'static str,

    pub volume: f32,

    pub pitch: f64,

    pub spread: f64,
}

pub const NUMBERS: Numbers = Numbers {
    side: 8,
    power: 40.0,
    radius: 8.0,
    spawn: 0.3,
    lift: 3.0,
    sound: "rustbm:sonicwave",
    volume: 4.0,
    pitch: 0.7,
    spread: 0.2,
};

fn ray_cost(cell: &Cell) -> Option<f32> {
    if cell.id == BEDROCK {
        None
    } else if cell.fluid {
        Some(2.0)
    } else {
        usual_cost(cell)
    }
}

fn is_explosive(cell: &Cell) -> bool {
    cell.id.starts_with("rustbm:") && cell.id.ends_with("_explosives")
}

#[derive(Debug)]
pub struct Wave {
    n: Numbers,
    shell: Shell,
    fired: bool,

    cursor: usize,
}

impl Wave {
    #[must_use]
    pub fn new(n: Numbers) -> Self {
        Self {
            n,
            shell: Shell::new(n.side, n.power, ray_cost),
            fired: false,
            cursor: 0,
        }
    }

    pub fn fire(&mut self, w: &mut World<'_>) -> Flow {
        if self.fired {
            return Flow::Again;
        }
        if self.shell.cast(w) == Flow::Pause {
            return Flow::Pause;
        }
        self.fired = true;
        let n = self.n;
        let pitch = (1.0 + (w.ground.random() - w.ground.random()) * n.spread) * n.pitch;
        w.acts.push(Act::Sound {
            name: n.sound,
            at: w.center,
            volume: n.volume,
            pitch: pitch as f32,
        });
        Flow::Again
    }

    pub fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.fire(w) == Flow::Pause {
            return Flow::Pause;
        }
        if f64::from(call) > self.n.radius {
            return Flow::Done;
        }
        if self.break_shell(w, call) == Flow::Pause {
            return Flow::Pause;
        }
        push_bodies(w, call, self.n);
        self.cursor = 0;
        Flow::Again
    }

    fn break_shell(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        let r = f64::from(call);
        let chance = self.n.spawn * (self.n.radius - r);
        let reached = self.shell.reached();
        while self.cursor < reached.len() {
            let pos = reached[self.cursor];
            let d = distance(centre_of(pos), w.center);
            if d > r || d < r - 3.0 {
                self.cursor += 1;
                continue;
            }
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let Some(cell) = w.ground.block(pos) else {
                self.cursor += 1;
                continue;
            };
            if cell.air || cell.id == BEDROCK || cell.id == OBSIDIAN {
                self.cursor += 1;
                continue;
            }
            if d < r - 1.0 || w.ground.random() * 3.0 >= 1.0 {
                if w.budget.blocks == 0 {
                    return Flow::Pause;
                }
                w.budget.blocks -= 1;
                if is_explosive(&cell) {
                    w.acts.push(Act::Light { pos });
                } else if w.ground.random() < chance {
                    let spin = [
                        (50.0 * w.ground.random()) as f32,
                        (100.0 * w.ground.random()) as f32,
                    ];
                    w.acts.push(Act::Lift {
                        pos,
                        motion: [0.0; 3],
                        spin,
                        gravity: GRAVITY,
                    });
                } else {
                    w.acts.push(Act::Set {
                        pos,
                        id: AIR.into(),
                    });
                }
            }
            self.cursor += 1;
        }
        Flow::Again
    }
}

fn push_bodies(w: &mut World<'_>, call: i32, n: Numbers) {
    let reach = 2.0 * f64::from(call);
    let c = w.center;
    let away = |d: f64| if d < 0.0 { -n.radius } else { n.radius };
    for body in w.bodies {
        if !body.touches(c, reach) {
            continue;
        }
        if body.class == Class::Missile {
            w.acts.push(Act::Detonate { body: body.id });
            break;
        }
        let dx = body.pos[0] - c[0];
        let dz = body.pos[2] - c[2];
        let mx = (away(dx) - dx) * 0.02 * w.ground.random();
        let my = n.lift * w.ground.random();
        let mz = (away(dz) - dz) * 0.02 * w.ground.random();
        w.acts.push(Act::Push {
            body: body.id,
            motion: [mx, my, mz],
        });
    }
}

fn centre_of(pos: Pos) -> [f64; 3] {
    pos.map(|k| f64::from(k) + 0.5)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[derive(Debug)]
pub struct Sonic {
    wave: Wave,
}

impl Sonic {
    #[must_use]
    pub fn new() -> Self {
        Self {
            wave: Wave::new(NUMBERS),
        }
    }
}

impl Default for Sonic {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Sonic {
    fn interval(&self) -> u32 {
        4
    }

    fn start(&mut self, w: &mut World<'_>) {
        let _ = self.wave.fire(w);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.wave.step(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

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
    fn nine_waves_then_done_with_one_sound() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut blast = Sonic::new();
        let mut flows = Vec::new();
        for call in 0..=9 {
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
        assert_eq!(flows.last(), Some(&Flow::Done));
        assert!(flows[..9].iter().all(|f| *f == Flow::Again));
        let sounds = acts
            .iter()
            .filter(|a| {
                matches!(
                    a,
                    Act::Sound {
                        name: "rustbm:sonicwave",
                        ..
                    }
                )
            })
            .count();
        assert_eq!(sounds, 1);
    }
}
