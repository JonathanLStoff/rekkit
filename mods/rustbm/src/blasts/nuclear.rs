use std::collections::HashSet;
use std::f64::consts::PI;

use super::{hurt_bodies, Act, Blast, Cell, Flow, Pos, World};
use crate::explosive::{Stage, What};

const RADIUS: f64 = 35.0;

const DAMAGE: f64 = 200_000.0;

const RAYS_PER_CALL: usize = 500;

const STEP_COST: f32 = 0.3 * 0.75 * 10.0;

const FLUID_COST: f32 = 1.0;

const OBSIDIAN_COST: f32 = 80.0;

const RESISTANCE_SCALE: f32 = 4.0;

const BEDROCK_ID: &str = "minecraft:bedrock";

const OBSIDIAN_ID: &str = "minecraft:obsidian";

#[derive(Debug, Clone, Copy)]
struct March {
    power: f32,
    at: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Cast,

    Sweep,
}

#[derive(Debug, Default)]
struct Crater {
    list: Vec<Pos>,
    seen: HashSet<Pos>,
}

impl Crater {
    fn add(&mut self, pos: Pos) {
        if self.seen.insert(pos) {
            self.list.push(pos);
        }
    }
}

#[derive(Debug)]
pub struct Nuclear {
    rays: Vec<[f64; 3]>,

    call: i32,

    ray: usize,

    march: Option<March>,

    crater: Crater,
    phase: Phase,

    cut: usize,
}

impl Nuclear {
    #[must_use]
    pub fn new() -> Self {
        Self {
            rays: Vec::new(),
            call: -1,
            ray: 0,
            march: None,
            crater: Crater::default(),
            phase: Phase::Cast,
            cut: 0,
        }
    }

    fn cast(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.rays.is_empty() {
            self.rays = ray_directions();
        }
        let first = call.max(0) as usize * RAYS_PER_CALL;
        if self.call != call {
            if self.call >= 0 {
                self.ray = first.min(self.rays.len());
            }
            self.call = call;
        }
        let end = (first + RAYS_PER_CALL + 1).min(self.rays.len());
        while self.ray < end {
            let march = self.march.get_or_insert_with(|| March {
                power: 200.0 - 200.0 * w.ground.random() as f32 / 2.0,
                at: w.center,
            });
            let dir = self.rays[self.ray];
            if !march_ray(w, dir, march, &mut self.crater) {
                return Flow::Pause;
            }
            self.march = None;
            self.ray += 1;
        }
        if first > self.rays.len() {
            return Flow::Done;
        }
        let tone = pitch(w);
        w.acts.push(Act::Sound {
            name: "rustbm:redmatter",
            at: w.center,
            volume: 4.0,
            pitch: tone,
        });
        Flow::Again
    }

    fn sweep(&mut self, w: &mut World<'_>) -> Flow {
        while let Some(&pos) = self.crater.list.get(self.cut) {
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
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
            self.cut += 1;
        }
        Flow::Again
    }
}

impl Default for Nuclear {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Nuclear {
    fn reach(&self) -> f64 {
        2.0 * RADIUS + 1.0
    }

    fn start(&mut self, w: &mut World<'_>) {
        hurt_bodies(w, RADIUS, DAMAGE, true);
        let tone = pitch(w);
        w.acts.push(Act::Sound {
            name: "rustbm:explosion",
            at: w.center,
            volume: 7.0,
            pitch: tone,
        });
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.phase == Phase::Cast {
            match self.cast(w, call) {
                Flow::Done => self.phase = Phase::Sweep,
                flow => return flow,
            }
        }
        if self.sweep(w) == Flow::Pause {
            return Flow::Pause;
        }
        finish(w);
        Flow::Done
    }
}

fn finish(w: &mut World<'_>) {
    hurt_bodies(w, RADIUS, DAMAGE, true);
    let tone = pitch(w);
    w.acts.push(Act::Sound {
        name: "rustbm:explosion",
        at: w.center,
        volume: 10.0,
        pitch: tone,
    });
    w.acts.push(Act::Next {
        what: What::Stage(Stage::Decay),
        at: w.center,
        grenade: false,
    });
    w.acts.push(Act::Next {
        what: What::Stage(Stage::Mutation),
        at: w.center,
        grenade: false,
    });
}

fn pitch(w: &mut World<'_>) -> f32 {
    ((1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7) as f32
}

fn march_ray(w: &mut World<'_>, dir: [f64; 3], march: &mut March, crater: &mut Crater) -> bool {
    let centre = w.center;
    while march.power > 0.0 && distance_sq(march.at, centre) <= RADIUS * RADIUS {
        if w.budget.cells == 0 {
            return false;
        }
        w.budget.cells -= 1;
        let pos = cell_of(march.at);
        let Some(cell) = w.ground.block(pos) else {
            return true;
        };
        if !cell.air {
            if cell.id == BEDROCK_ID {
                return true;
            }
            march.power -= cost(&cell);
            if march.power > 0.0 {
                crater.add(pos);
            }
        }
        march.at = [
            march.at[0] + dir[0],
            march.at[1] + dir[1],
            march.at[2] + dir[2],
        ];
        march.power -= STEP_COST;
    }
    true
}

fn cost(cell: &Cell) -> f32 {
    if cell.fluid {
        FLUID_COST
    } else if cell.id == OBSIDIAN_ID {
        OBSIDIAN_COST
    } else {
        cell.resistance * RESISTANCE_SCALE
    }
}

fn ray_directions() -> Vec<[f64; 3]> {
    let steps = (PI / (1.0 / 35.0_f64).atan()).ceil() as usize;
    let mut rays = Vec::with_capacity(2 * steps * steps);
    for phi_n in 0..2 * steps {
        for theta_n in 0..steps {
            let phi = PI * 2.0 / steps as f64 * phi_n as f64;
            let theta = PI / steps as f64 * theta_n as f64;
            rays.push([
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ]);
        }
    }
    rays
}

fn cell_of(p: [f64; 3]) -> Pos {
    p.map(|k| k.floor() as i32)
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

    struct Bedrock;

    impl Ground for Bedrock {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(Cell {
                id: BEDROCK_ID.into(),
                resistance: 3_600_000.0,
                hardness: -1.0,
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
    fn ray_list_has_two_steps_squared_rays() {
        assert_eq!(ray_directions().len(), 2 * 110 * 110);
    }

    #[test]
    fn bedrock_stops_every_ray_and_nothing_is_removed() {
        let mut ground = Bedrock;
        let mut acts = Vec::new();
        let mut blast = Nuclear::new();
        let mut call = 0;
        let mut calls = 0;
        loop {
            let mut budget = Budget::default();
            let mut w = World {
                center: [0.0, 64.0, 0.0],
                ground: &mut ground,
                bodies: &[],
                acts: &mut acts,
                budget: &mut budget,
            };
            if call == 0 {
                blast.start(&mut w);
            }
            match blast.step(&mut w, call) {
                Flow::Again => {
                    calls += 1;
                    call += 1;
                }
                Flow::Pause => {}
                Flow::Done => break,
            }
        }
        assert_eq!(calls, 49);
        assert!(!acts.iter().any(|a| matches!(a, Act::Remove { .. })));
    }
}
