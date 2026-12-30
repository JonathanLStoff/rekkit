use std::collections::HashSet;

use super::{Act, Blast, Body, Flow, Pos, World};

const RADIUS: i32 = 35;

const TAKE_LIMIT: u32 = 6;

const PULL_SIDE: f64 = 0.0005;

const PULL_UP: f64 = 0.0012;

const HIT_RANGE: f64 = 4.0;

const HIT_EVERY: i32 = 5;

const START_POWER: f32 = 5.0;

const HIT_POWER: f32 = 3.0;

const RESCAN_EVERY: i32 = 200;

const END_CHANCE: f64 = 0.15;

const FLY_CHANCE: f64 = 0.2;

const GRAVITY: f32 = 0.045;

const AIR_ID: &str = "minecraft:air";

#[derive(Debug)]
pub struct RedMatter {
    call: i32,

    shell: i32,

    first: i32,

    cell: usize,

    taken: u32,

    gone: HashSet<Pos>,
}

impl RedMatter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            call: -1,
            shell: 1,
            first: 1,
            cell: 0,
            taken: 0,
            gone: HashSet::new(),
        }
    }

    fn begin(&mut self, call: i32) {
        if self.call != call {
            self.call = call;

            if call % RESCAN_EVERY == 0 {
                self.first = 1;
            }
            self.shell = self.first;
            self.cell = 0;
            self.taken = 0;
            self.gone.clear();
        }
    }

    fn scan(&mut self, w: &mut World<'_>) -> Flow {
        let base = w.center.map(|k| k.floor() as i32);
        while self.shell < RADIUS {
            let r = self.shell;
            let side = (2 * r) as usize;
            while self.cell < side * side * side {
                let i = self.cell;
                let offset = [
                    (i / (side * side)) as i32 - r,
                    ((i / side) % side) as i32 - r,
                    (i % side) as i32 - r,
                ];
                let d2: i32 = offset.iter().map(|k| k * k).sum();
                let dist = f64::from(d2).sqrt();
                let (outer, inner) = (f64::from(r), f64::from(r) - 2.0);
                if dist > outer || dist < inner {
                    self.cell += 1;
                    continue;
                }
                let pos = [
                    base[0] + offset[0],
                    base[1] + offset[1],
                    base[2] + offset[2],
                ];
                if self.gone.contains(&pos) {
                    self.cell += 1;
                    continue;
                }
                if w.budget.cells == 0 {
                    return Flow::Pause;
                }
                w.budget.cells -= 1;
                let Some(cell) = w.ground.block(pos) else {
                    self.cell += 1;
                    continue;
                };

                if cell.air || cell.hardness <= -1.0 {
                    self.cell += 1;
                    continue;
                }
                if w.budget.blocks == 0 {
                    return Flow::Pause;
                }
                w.budget.blocks -= 1;
                if !cell.fluid && w.ground.random() < FLY_CHANCE {
                    let spin = [
                        (50.0 * w.ground.random()) as f32,
                        (50.0 * w.ground.random()) as f32,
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
                        id: AIR_ID.into(),
                    });
                }
                self.gone.insert(pos);
                self.cell += 1;
                if !cell.fluid {
                    self.taken += 1;
                    if self.taken > TAKE_LIMIT - 1 {
                        return Flow::Again;
                    }
                }
            }
            if self.taken == 0 && self.gone.is_empty() {
                self.first = r + 1;
            }
            self.shell += 1;
            self.cell = 0;
        }
        Flow::Again
    }

    fn pull_and_hit(&self, w: &mut World<'_>, call: i32) {
        let centre = w.center;
        let bodies: &[Body] = w.bodies;
        let mut hit = false;
        for body in bodies {
            if body.creative || !body.touches(centre, f64::from(RADIUS)) {
                continue;
            }
            let d = [
                body.pos[0] - centre[0],
                body.pos[1] - centre[1],
                body.pos[2] - centre[2],
            ];
            w.acts.push(Act::Push {
                body: body.id,
                motion: pull(d),
            });
            if length(d) < HIT_RANGE {
                if !hit && call % HIT_EVERY == 0 {
                    w.acts.push(Act::Explode {
                        at: body.pos,
                        power: HIT_POWER,
                        fire: true,
                    });
                    hit = true;
                }
                if body.living {
                    w.acts.push(Act::SoftFall { body: body.id });
                } else if body.kind == "minecraft:tnt" {
                    w.acts.push(Act::Detonate { body: body.id });
                } else {
                    w.acts.push(Act::Discard { body: body.id });
                }
            }
        }
    }
}

impl Default for RedMatter {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for RedMatter {
    fn start(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Explode {
            at: w.center,
            power: START_POWER,
            fire: true,
        });
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.begin(call);
        if self.scan(w) == Flow::Pause {
            return Flow::Pause;
        }
        self.pull_and_hit(w, call);
        let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) as f32;
        w.acts.push(Act::Sound {
            name: "rustbm:redmatter",
            at: w.center,
            volume: 4.0,
            pitch,
        });

        if w.ground.blast_near(HIT_RANGE) {
            let boom = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7;
            w.acts.push(Act::Sound {
                name: "rustbm:explosion",
                at: w.center,
                volume: 7.0,
                pitch: boom as f32,
            });
            if w.ground.random() < END_CHANCE {
                w.acts.push(Act::EndBlasts { range: HIT_RANGE });
                return Flow::Done;
            }
        }
        Flow::Again
    }
}

fn pull(d: [f64; 3]) -> [f64; 3] {
    let edge = f64::from(RADIUS);
    let sx = if d[0] < 0.0 { -edge } else { edge };
    let sy = if d[1] > 0.0 { -edge } else { edge };
    let sz = if d[2] < 0.0 { -edge } else { edge };
    [
        -(sx - d[0]) * d[0].abs() * PULL_SIDE,
        (sy - d[1]) * d[1].abs() * PULL_UP,
        -(sz - d[2]) * d[2].abs() * PULL_SIDE,
    ]
}

fn length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Cell, Ground};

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

    #[test]
    fn a_call_takes_six_blocks_innermost_first() {
        let mut ground = Stone;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut blast = RedMatter::new();
        let mut w = World {
            center: [0.5, 64.5, 0.5],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        assert_eq!(blast.step(&mut w, 0), Flow::Again);
        let removed: Vec<Pos> = acts
            .iter()
            .filter_map(|a| match a {
                Act::Set { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(removed.len(), 6);
        assert_eq!(removed[0], [-1, 64, 0]);
    }

    #[test]
    fn pull_draws_bodies_towards_the_centre() {
        assert!(pull([1.0, 0.0, 0.0])[0] < 0.0);
        assert!(pull([-1.0, 0.0, 0.0])[0] > 0.0);
    }
}
