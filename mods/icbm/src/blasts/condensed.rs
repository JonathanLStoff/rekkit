use super::{hurt_bodies, usual_cost, Act, Blast, Flow, Shell, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Cast,

    Sweep,
}

#[derive(Debug)]
pub struct Condensed {
    shell: Shell,
    phase: Phase,
}

impl Condensed {
    #[must_use]
    pub fn new() -> Self {
        Self {
            shell: Shell::new(16, 2.0, usual_cost),
            phase: Phase::Cast,
        }
    }
}

impl Default for Condensed {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Condensed {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        if self.phase == Phase::Cast {
            if self.shell.cast(w) == Flow::Pause {
                return Flow::Pause;
            }
            self.phase = Phase::Sweep;
            explode(w);
        }
        match self.shell.sweep(w, false) {
            Flow::Pause => Flow::Pause,
            _ => Flow::Done,
        }
    }
}

fn explode(w: &mut World<'_>) {
    let pitch = (1.0 + (w.ground.random() - w.ground.random()) * 0.2) * 0.7;
    w.acts.push(Act::Sound {
        name: "entity.generic.explode",
        at: w.center,
        volume: 4.0,
        pitch: pitch as f32,
    });
    hurt_bodies(w, 2.0, 10.0, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Cell, Ground, Pos};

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
    fn pauses_across_ticks_then_sounds_once() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut blast = Condensed::new();
        let mut flow = Flow::Pause;
        for _ in 0..100 {
            let mut w = World {
                center: [0.0, 64.0, 0.0],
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
        let sounds = acts
            .iter()
            .filter(|a| matches!(a, Act::Sound { name: "entity.generic.explode", volume, .. } if *volume == 4.0))
            .count();
        assert_eq!(sounds, 1);
    }

    #[test]
    fn empty_budget_pauses_before_the_sound() {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut budget = Budget {
            cells: 0,
            blocks: 0,
        };
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        assert_eq!(Condensed::new().step(&mut w, 0), Flow::Pause);
        assert!(acts.is_empty());
    }
}
