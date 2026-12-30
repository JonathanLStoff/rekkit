use std::collections::HashMap;

use super::exothermic::DAY;
use super::{usual_cost, Act, Blast, Cell, Flow, Pos, Shell, World};

const RADIUS: i32 = 50;

pub(crate) const AIR: &str = "minecraft:air";
pub(crate) const WATER: &str = "minecraft:water";
pub(crate) const LAVA: &str = "minecraft:lava";
pub(crate) const FIRE: &str = "minecraft:fire";
pub(crate) const SNOW: &str = "minecraft:snow";
pub(crate) const ICE: &str = "minecraft:ice";
const NETHERRACK: &str = "minecraft:netherrack";
const STONE: &str = "minecraft:stone";
const GRASS: &str = "minecraft:grass_block";
const DIRT: &str = "minecraft:dirt";

pub(crate) type Rule = fn(&mut World<'_>, &mut Changes, Pos);

#[derive(Debug, Default)]
pub(crate) struct Changes(HashMap<Pos, Cell>);

impl Changes {
    pub(crate) fn cell(&self, w: &mut World<'_>, pos: Pos) -> Option<Cell> {
        w.budget.cells -= 1;
        match self.0.get(&pos) {
            Some(cell) => Some(cell.clone()),
            None => w.ground.block(pos),
        }
    }

    pub(crate) fn set(&mut self, w: &mut World<'_>, pos: Pos, id: &'static str, solid: bool) {
        w.budget.blocks -= 1;
        w.acts.push(Act::Set { pos, id: id.into() });
        self.0.insert(
            pos,
            Cell {
                id: id.into(),
                resistance: 0.0,
                hardness: 0.0,
                solid,
                fluid: false,
                air: id == AIR,
            },
        );
    }
}

fn stage_cost(cell: &Cell) -> Option<f32> {
    if cell.fluid {
        Some(1.0)
    } else {
        usual_cost(cell)
    }
}

#[derive(Debug)]
pub(crate) struct Ring {
    shell: Shell,
    cast: bool,
    cursor: usize,
    changes: Changes,
    cap: i32,
    sound: &'static str,
    rule: Rule,
}

impl Ring {
    pub(crate) fn new(radius: i32, sound: &'static str, rule: Rule) -> Self {
        Self {
            shell: Shell::new(radius as usize, radius as f32, stage_cost),
            cast: false,
            cursor: 0,
            changes: Changes::default(),
            cap: radius,
            sound,
            rule,
        }
    }

    pub(crate) fn run(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        let (sound, cap) = (self.sound, self.cap);
        if !self.cast {
            if self.shell.cast(w) == Flow::Pause {
                return Flow::Pause;
            }
            self.cast = true;
        }
        let Self {
            shell,
            cursor,
            changes,
            rule,
            ..
        } = self;
        let radius = f64::from(call);
        let points = shell.reached();
        while *cursor < points.len() {
            let pos = points[*cursor];
            let d = distance(w.center, pos);
            if d <= radius && d >= radius - 2.0 {
                if w.budget.cells < 2 || w.budget.blocks < 2 {
                    return Flow::Pause;
                }
                let chance = radius - w.ground.random() * d;
                if chance > d * 0.55 {
                    rule(w, changes, pos);
                }
            }
            *cursor += 1;
        }
        *cursor = 0;
        changes.0.clear();
        let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) as f32;
        w.acts.push(Act::Sound {
            name: sound,
            at: w.center.map(|c| c + 0.5),
            volume: 6.0,
            pitch,
        });
        if call <= cap {
            Flow::Again
        } else {
            Flow::Done
        }
    }
}

fn distance(center: [f64; 3], pos: Pos) -> f64 {
    (0..3)
        .map(|a| (f64::from(pos[a]) - center[a]).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn ignite(w: &mut World<'_>, changes: &mut Changes, pos: Pos) {
    let Some(here) = changes.cell(w, pos) else {
        return;
    };
    if here.id == WATER || here.id == ICE {
        changes.set(w, pos, AIR, false);
        return;
    }
    if here.id != AIR && here.id != SNOW {
        return;
    }
    let below_pos = [pos[0], pos[1] - 1, pos[2]];
    let Some(below) = changes.cell(w, below_pos) else {
        return;
    };
    if !below.solid {
        return;
    }
    if w.ground.random() > 0.999 {
        changes.set(w, pos, LAVA, false);
    } else {
        changes.set(w, pos, FIRE, false);
        if [STONE, GRASS, DIRT].contains(&below.id.as_str()) && w.ground.random() > 0.75 {
            changes.set(w, below_pos, NETHERRACK, true);
        }
    }
}

#[derive(Debug)]
pub struct Conflagration {
    ring: Ring,
}

impl Conflagration {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ring: Ring::new(RADIUS, "rustbm:explosionfire", ignite),
        }
    }
}

impl Default for Conflagration {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Conflagration {
    fn every_tick(&mut self, w: &mut World<'_>) {
        let time = w.ground.day_time();
        if time % DAY < 18_000 {
            w.acts.push(Act::DayTime(time + 150));
        }
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.ring.run(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

    struct Floor;

    impl Ground for Floor {
        fn block(&self, pos: Pos) -> Option<Cell> {
            let air = pos[1] >= 0;
            Some(Cell {
                id: if air { AIR } else { STONE }.into(),
                resistance: 6.0,
                hardness: 1.5,
                solid: !air,
                fluid: false,
                air,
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
    fn air_over_solid_ground_burns() {
        let mut ground = Floor;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut changes = Changes::default();
        let mut w = World {
            center: [0.0; 3],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        ignite(&mut w, &mut changes, [0, 0, 0]);
        assert_eq!(
            acts,
            vec![Act::Set {
                pos: [0, 0, 0],
                id: FIRE.into()
            }]
        );
    }
}
