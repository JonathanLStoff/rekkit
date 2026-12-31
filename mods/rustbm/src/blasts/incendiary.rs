use super::{usual_cost, Act, Blast, Cell, Flow, Pos, Shell, World};

const AIR: &str = "minecraft:air";
const FIRE: &str = "minecraft:fire";
const ICE: &str = "minecraft:ice";
const SNOW: &str = "minecraft:snow";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Cast,

    Change,
}

#[derive(Debug)]
pub struct Incendiary {
    radius: usize,
    phase: Phase,
    shell: Shell,

    at: usize,
}

impl Incendiary {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        let radius = if grenade { 7 } else { 14 };
        Self {
            radius,
            phase: Phase::Cast,
            shell: Shell::new(radius, radius as f32, usual_cost),
            at: 0,
        }
    }

    fn change(&self, w: &mut World<'_>, pos: Pos) -> Option<&'static str> {
        let cell = w.ground.block(pos)?;
        let d = distance(w.center, pos);
        let chance = self.radius as f64 - w.ground.random() * d;
        if chance <= d * 0.55 {
            return None;
        }
        if cell.air || cell.id == SNOW {
            w.budget.cells = w.budget.cells.saturating_sub(1);
            let below = w.ground.block([pos[0], pos[1] - 1, pos[2]]);
            return below.is_some_and(|c: Cell| c.solid).then_some(FIRE);
        }
        (cell.id == ICE).then_some(AIR)
    }
}

impl Blast for Incendiary {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        if self.phase == Phase::Cast {
            if self.shell.cast(w) == Flow::Pause {
                return Flow::Pause;
            }
            self.phase = Phase::Change;
        }
        while self.at < self.shell.reached().len() {
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let pos = self.shell.reached()[self.at];
            if let Some(id) = self.change(w, pos) {
                if w.budget.blocks == 0 {
                    return Flow::Pause;
                }
                w.budget.blocks -= 1;
                w.acts.push(Act::Set { pos, id: id.into() });
            }
            self.at += 1;
        }
        let c = w.center;
        let pitch = 1.0 + (w.ground.random() - w.ground.random()) * 0.2;
        w.acts.push(Act::Sound {
            name: "rustbm:explosionfire",
            at: c.map(|v| v + 0.5),
            volume: 4.0,
            pitch: pitch as f32,
        });
        Flow::Done
    }
}

fn distance(center: [f64; 3], pos: Pos) -> f64 {
    let sum: f64 = center
        .iter()
        .zip(pos)
        .map(|(c, p)| (c - (f64::from(p) + 0.5)).powi(2))
        .sum();
    sum.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground};

    struct Floor;

    impl Ground for Floor {
        fn block(&self, pos: Pos) -> Option<Cell> {
            let stone = pos[1] < 60;
            Some(Cell {
                id: if stone { "minecraft:stone" } else { AIR }.into(),
                resistance: if stone { 1.0 } else { 0.0 },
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
    fn fire_only_sits_on_air_over_solid_ground() {
        let mut ground = Floor;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut blast = Incendiary::new(false);
        let mut flow = Flow::Pause;
        for _ in 0..500 {
            let mut w = World {
                center: [0.5, 59.5, 0.5],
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
        let fires: Vec<Pos> = acts
            .iter()
            .filter_map(|a| match a {
                Act::Set { pos, id } if id == FIRE => Some(*pos),
                _ => None,
            })
            .collect();
        assert!(!fires.is_empty());
        assert!(fires.iter().all(|p| p[1] == 60));
    }
}
