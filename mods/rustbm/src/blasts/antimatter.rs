use super::{hurt_bodies, Act, Blast, Flow, World};

const RADIUS: i32 = 40;

const SIDE: usize = 2 * RADIUS as usize;

const CUBE: usize = SIDE * SIDE * SIDE;

const HURT_RADIUS: f64 = 80.0;

const DAMAGE: f64 = 2_147_483_647.0;

const CLEAR_CALL: i32 = 1;

const BEDROCK_ID: &str = "minecraft:bedrock";

#[derive(Debug)]
pub struct Antimatter {
    destroy_bedrock: bool,

    next: usize,
}

impl Antimatter {
    #[must_use]
    pub fn new(destroy_bedrock: bool) -> Self {
        Self {
            destroy_bedrock,
            next: 0,
        }
    }

    fn clear(&mut self, w: &mut World<'_>) -> Flow {
        let base = risen(w.center).map(|k| k.floor() as i32);
        while self.next < CUBE {
            let i = self.next;
            let offset = [
                (i / (SIDE * SIDE)) as i32 - RADIUS,
                ((i / SIDE) % SIDE) as i32 - RADIUS,
                (i % SIDE) as i32 - RADIUS,
            ];
            let d2: i32 = offset.iter().map(|k| k * k).sum();
            if d2 >= RADIUS * RADIUS {
                self.next += 1;
                continue;
            }
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let pos = [
                base[0] + offset[0],
                base[1] + offset[1],
                base[2] + offset[2],
            ];
            if let Some(cell) = w.ground.block(pos) {
                let breakable = self.destroy_bedrock || cell.id != BEDROCK_ID;

                let sure = d2 < (RADIUS - 1) * (RADIUS - 1);
                if !cell.air && breakable && (sure || w.ground.random() > 0.7) {
                    if w.budget.blocks == 0 {
                        return Flow::Pause;
                    }
                    w.budget.blocks -= 1;
                    w.acts.push(Act::Set {
                        pos,
                        id: "minecraft:air".into(),
                    });
                }
            }
            self.next += 1;
        }
        Flow::Done
    }
}

fn risen([x, y, z]: [f64; 3]) -> [f64; 3] {
    [x, y + 5.0, z]
}

impl Blast for Antimatter {
    fn reach(&self) -> f64 {
        2.0 * HURT_RADIUS + 6.0
    }

    fn start(&mut self, w: &mut World<'_>) {
        let pitch = (w.ground.random() * 0.1 + 0.9) as f32;
        w.acts.push(Act::Sound {
            name: "rustbm:antimatter",
            at: w.center,
            volume: 7.0,
            pitch,
        });
        hurt_bodies(w, HURT_RADIUS, DAMAGE, true);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if call != CLEAR_CALL {
            return if call > RADIUS {
                Flow::Done
            } else {
                Flow::Again
            };
        }
        self.clear(w)
    }

    fn end(&mut self, w: &mut World<'_>) {
        w.center = risen(w.center);
        hurt_bodies(w, HURT_RADIUS, DAMAGE, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Cell, Ground};

    struct Stone;

    impl Ground for Stone {
        fn block(&self, _pos: [i32; 3]) -> Option<Cell> {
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
    fn clears_the_inner_sphere_and_keeps_the_outer_shell() {
        let mut ground = Stone;
        let mut acts = Vec::new();
        let mut blast = Antimatter::new(false);
        let mut flow = Flow::Pause;
        while flow != Flow::Done {
            let mut budget = Budget::default();
            let mut w = World {
                center: [0.5, 64.5, 0.5],
                ground: &mut ground,
                bodies: &[],
                acts: &mut acts,
                budget: &mut budget,
            };
            flow = blast.step(&mut w, CLEAR_CALL);
        }
        let mut expected = 0;
        for x in -RADIUS..RADIUS {
            for y in -RADIUS..RADIUS {
                for z in -RADIUS..RADIUS {
                    if x * x + y * y + z * z < (RADIUS - 1) * (RADIUS - 1) {
                        expected += 1;
                    }
                }
            }
        }
        let cleared = acts.iter().filter(|a| matches!(a, Act::Set { .. })).count();
        assert_eq!(cleared, expected);
    }
}
