use super::conflagration::{Changes, Ring, AIR, FIRE, ICE, LAVA, SNOW};
use super::{Blast, Flow, Pos, World};

const RADIUS: i32 = 40;

fn thaw(w: &mut World<'_>, changes: &mut Changes, pos: Pos) {
    let Some(here) = changes.cell(w, pos) else {
        return;
    };
    if here.id == FIRE || here.id == LAVA {
        changes.set(w, pos, SNOW, false);
        return;
    }
    if here.id != AIR {
        return;
    }
    let Some(below) = changes.cell(w, [pos[0], pos[1] - 1, pos[2]]) else {
        return;
    };
    if below.id != ICE && below.id != AIR {
        changes.set(w, pos, ICE, true);
    }
}

#[derive(Debug)]
pub struct Frost {
    ring: Ring,
}

impl Frost {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ring: Ring::new(RADIUS, "rustbm:redmatter", thaw),
        }
    }
}

impl Default for Frost {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Frost {
    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.ring.run(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Act, Budget, Cell, Ground};

    struct Blaze;

    impl Ground for Blaze {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(Cell {
                id: FIRE.into(),
                resistance: 0.0,
                hardness: 0.0,
                solid: false,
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
    fn fire_turns_to_snow() {
        let mut ground = Blaze;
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
        thaw(&mut w, &mut changes, [0, 0, 0]);
        assert_eq!(
            acts,
            vec![Act::Set {
                pos: [0, 0, 0],
                id: SNOW.into()
            }]
        );
    }
}
