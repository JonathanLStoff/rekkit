use super::{length, minus, Act, Blast, Flow, World};

const RADIUS: f64 = 20.0;

const LAST_CALL: i32 = 160;

const TELEPORT: f64 = 4.0;

const PULL: f64 = 6.0e-4;

const LIFT: f64 = 0.0011;

const ENDERMEN: usize = 20;

const CLOUD: i32 = 20;

#[derive(Debug, Default)]
pub struct Ender;

impl Ender {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Blast for Ender {
    fn start(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Explode {
            at: w.center,
            power: 5.0,
            fire: true,
        });
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if call > LAST_CALL {
            return Flow::Done;
        }
        let c = w.center;
        let mut boomed = false;
        for body in w.bodies {
            if !body.touches(c, RADIUS) {
                continue;
            }
            let [dx, dy, dz] = minus(body.pos, c);
            let toward = |d: f64| if d < 0.0 { -RADIUS } else { RADIUS };
            let up = if body.pos[1] > c[1] { -RADIUS } else { RADIUS };
            w.acts.push(Act::Push {
                body: body.id,
                motion: [
                    -((toward(dx) - dx) * dx.abs() * PULL),
                    (up - dy) * dy.abs() * LIFT,
                    -((toward(dz) - dz) * dz.abs() * PULL),
                ],
            });
            if length([dx, dy, dz]) < TELEPORT {
                if !boomed && call % 5 == 0 {
                    boomed = true;
                    w.acts.push(Act::Particles {
                        name: "hugeexplosion",
                        at: body.pos,
                        motion: [0.0; 3],
                    });
                }
                w.acts.push(Act::ToEnd { body: body.id });
            }
        }
        cloud(w, CLOUD - call * CLOUD / LAST_CALL);
        let pitch = w.ground.random() * 0.4 + 0.8;
        w.acts.push(Act::Sound {
            name: "block.portal.ambient",
            at: c,
            volume: 2.0,
            pitch: pitch as f32,
        });
        Flow::Again
    }

    fn end(&mut self, w: &mut World<'_>) {
        for _ in 0..ENDERMEN {
            w.acts.push(Act::Spawn {
                kind: "minecraft:enderman",
                at: w.center,
            });
        }
    }
}

fn cloud(w: &mut World<'_>, radius: i32) {
    let chance = (0.001 * f64::from(radius)).max(0.01);
    for x in -radius..radius {
        for y in -radius..radius {
            for z in -radius..radius {
                let far = f64::from(x * x + y * y + z * z).sqrt();
                if far >= f64::from(radius)
                    || far <= f64::from(radius - 1)
                    || w.ground.random() >= chance
                {
                    continue;
                }
                let at = std::array::from_fn(|a| w.center[a] + f64::from([x, y, z][a]));
                if !w
                    .ground
                    .block(at.map(|c: f64| c.floor() as i32))
                    .is_some_and(|cell| cell.air)
                {
                    continue;
                }
                let motion = std::array::from_fn(|_| (w.ground.random() - 0.5) * 0.5);
                w.acts.push(Act::Particles {
                    name: "portal",
                    at,
                    motion,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Body, Budget, Cell, Class, Ground, Pos};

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

    fn pig(id: u32, pos: [f64; 3]) -> Body {
        Body {
            id,
            pos,
            size: [0.9, 0.9, 0.9],
            kind: "minecraft:pig".into(),
            class: Class::Other,
            creative: false,
            living: true,
        }
    }

    fn tick(bodies: &[Body], call: i32) -> Vec<Act> {
        let mut ground = Air;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        assert_eq!(Ender::new().step(&mut w, call), Flow::Again);
        acts
    }

    #[test]
    fn a_body_out_to_the_side_is_pulled_toward_the_centre() {
        let acts = tick(&[pig(1, [10.0, 64.0, 0.0])], 1);
        let motion = acts.iter().find_map(|a| match a {
            Act::Push { motion, .. } => Some(*motion),
            _ => None,
        });
        assert!(motion.is_some_and(|m| m[0] < 0.0));
    }

    #[test]
    fn a_body_within_four_blocks_is_sent_and_the_cloud_shows_on_every_fifth_call() {
        let acts = tick(&[pig(1, [2.0, 64.0, 0.0])], 5);
        assert!(acts.contains(&Act::ToEnd { body: 1 }));
        assert!(acts.iter().any(|a| matches!(
            a,
            Act::Particles {
                name: "hugeexplosion",
                ..
            }
        )));
    }
}
