use super::{usual_cost, Act, Blast, Cell, Class, Flow, Pos, Shell, World};

const BEDROCK: &str = "minecraft:bedrock";

const OBSIDIAN: &str = "minecraft:obsidian";

const AIR: &str = "minecraft:air";

const SIDE: usize = 15;

const RADIUS: f64 = 15.0;

const LAST_CALL: i32 = 2400;

const BLOCKS_PER_CALL: u32 = 20;

const LIFT_TOP: f64 = 100.0;

const LIFT: f64 = 0.15;

const TOP_SPEED: f64 = 0.4;

const GRAVITY: f32 = 0.0;

const DRIFT: f64 = 0.15;

const SETTLE_HALF: f64 = RADIUS + 1.0;

const SOUND: &str = "icbm:antigravity";

const VOLUME: f32 = 6.0;

const PITCH: f64 = 0.7;

fn ray_cost(cell: &Cell) -> Option<f32> {
    if cell.id == BEDROCK {
        None
    } else if cell.fluid {
        Some(1.0)
    } else {
        usual_cost(cell)
    }
}

fn centre_of(pos: Pos) -> [f64; 3] {
    pos.map(|k| f64::from(k) + 0.5)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

fn in_lift_box(pos: [f64; 3], size: [f64; 3], c: [f64; 3]) -> bool {
    let (hx, hz) = (size[0] / 2.0, size[2] / 2.0);
    pos[0] + hx >= c[0] - RADIUS
        && pos[0] - hx <= c[0] + RADIUS
        && pos[2] + hz >= c[2] - RADIUS
        && pos[2] - hz <= c[2] + RADIUS
        && pos[1] <= LIFT_TOP
        && pos[1] + size[1] >= c[1] - RADIUS
}

fn lift_bodies(w: &mut World<'_>) {
    let c = w.center;
    for body in w.bodies {
        if body.class == Class::Flying
            || body.pos[1] >= c[1] + 100.0
            || !in_lift_box(body.pos, body.size, c)
        {
            continue;
        }
        w.acts.push(Act::Rise {
            body: body.id,
            by: LIFT,
            below: TOP_SPEED,
        });
    }
}

#[derive(Debug)]
pub struct AntiGravitational {
    shell: Shell,
    fired: bool,

    far: f64,

    cursor: usize,

    taken: u32,

    reach: f64,
}

impl AntiGravitational {
    #[must_use]
    pub fn new() -> Self {
        Self {
            shell: Shell::new(SIDE, RADIUS as f32, ray_cost),
            fired: false,
            far: 0.0,
            cursor: 0,
            taken: 0,
            reach: RADIUS + 1.0,
        }
    }

    fn fire(&mut self, w: &mut World<'_>) -> Flow {
        if self.fired {
            return Flow::Again;
        }
        if self.shell.cast(w) == Flow::Pause {
            return Flow::Pause;
        }
        self.fired = true;
        self.far = self
            .shell
            .reached()
            .iter()
            .map(|&pos| distance(centre_of(pos), w.center))
            .fold(0.0, f64::max);
        let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * PITCH;
        w.acts.push(Act::Sound {
            name: SOUND,
            at: w.center,
            volume: VOLUME,
            pitch: pitch as f32,
        });
        Flow::Again
    }

    fn break_shell(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        let r = f64::from(call);
        if r - 2.0 > self.far {
            return Flow::Again;
        }
        let chance = 0.3 * (RADIUS - r);
        let reached = self.shell.reached();
        while self.cursor < reached.len() && self.taken < BLOCKS_PER_CALL {
            let pos = reached[self.cursor];
            let d = distance(centre_of(pos), w.center);
            if d > r || d < r - 2.0 {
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
                if w.ground.random() < chance {
                    let spin = [
                        (50.0 * w.ground.random()) as f32,
                        (100.0 * w.ground.random()) as f32,
                    ];
                    let motion = [0.0, (0.15 * w.ground.random()).max(0.1), 0.0];
                    w.acts.push(Act::Lift {
                        pos,
                        motion,
                        spin,
                        gravity: GRAVITY,
                    });
                } else {
                    w.acts.push(Act::Set {
                        pos,
                        id: AIR.into(),
                    });
                }
                self.taken += 1;
            }
            self.cursor += 1;
        }
        Flow::Again
    }
}

impl Default for AntiGravitational {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for AntiGravitational {
    fn reach(&self) -> f64 {
        self.reach
    }

    fn interval(&self) -> u32 {
        1
    }

    fn start(&mut self, w: &mut World<'_>) {
        let _ = self.fire(w);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.reach = (LIFT_TOP - w.center[1]).clamp(RADIUS, LIFT_TOP) + 1.0;
        if self.fire(w) == Flow::Pause {
            return Flow::Pause;
        }
        if self.break_shell(w, call) == Flow::Pause {
            return Flow::Pause;
        }
        lift_bodies(w);
        self.cursor = 0;
        self.taken = 0;
        if call > LAST_CALL {
            w.acts.push(Act::Settle {
                centre: w.center,
                radius: SETTLE_HALF,
                up: SETTLE_HALF + DRIFT * f64::from(LAST_CALL),
            });
            Flow::Done
        } else {
            Flow::Again
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Body, Budget, Ground};

    struct Air;

    impl Ground for Air {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(Cell {
                id: AIR.into(),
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
    fn lasts_through_call_2400_and_ends_at_2401() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut blast = AntiGravitational::new();
        let mut last = Flow::Pause;
        for call in 0..=2401 {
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
                    last = flow;
                    break;
                }
            }
            if call == 2400 {
                assert_eq!(last, Flow::Again);
            }
        }
        assert_eq!(last, Flow::Done);
    }

    #[test]
    fn lifts_only_bodies_below_the_top_and_not_floating_blocks() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let bodies = [
            Body {
                id: 1,
                pos: [0.0, 70.0, 0.0],
                size: [0.6, 1.8, 0.6],
                kind: "minecraft:pig".into(),
                class: Class::Other,
                creative: false,
                living: true,
            },
            Body {
                id: 2,
                pos: [0.0, 70.0, 0.0],
                size: [0.6, 1.8, 0.6],
                kind: "icbm:flying_block".into(),
                class: Class::Flying,
                creative: false,
                living: false,
            },
        ];
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        lift_bodies(&mut w);
        assert_eq!(
            acts,
            vec![Act::Rise {
                body: 1,
                by: LIFT,
                below: TOP_SPEED,
            }]
        );
    }
}
