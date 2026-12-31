use super::{Act, Blast, Flow, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dose {
    pub name: &'static str,

    pub ticks: i32,
}

const CHEMICAL: [Dose; 4] = [
    Dose {
        name: "rustbm:toxin",
        ticks: 600,
    },
    Dose {
        name: "minecraft:nausea",
        ticks: 400,
    },
    Dose {
        name: "minecraft:hunger",
        ticks: 400,
    },
    Dose {
        name: "minecraft:weakness",
        ticks: 400,
    },
];

#[must_use]
pub fn reach(radius: i32, grenade: bool) -> i32 {
    if grenade {
        radius / 2
    } else {
        radius
    }
}

pub(super) fn cloud(w: &mut World<'_>, radius: i32, doses: &[Dose]) {
    let c = w.center;
    let r = f64::from(radius);
    for body in w.bodies.iter().filter(|b| b.living && b.touches(c, r)) {
        for dose in doses {
            w.acts.push(Act::Effect {
                body: body.id,
                name: dose.name,
                ticks: dose.ticks,
                amplifier: 0,
            });
        }
    }
    let pitch = 1.0 + (w.ground.random() - w.ground.random()) * 0.2;
    w.acts.push(Act::Sound {
        name: "rustbm:gasleak",
        at: [c[0] + 0.5, c[1] + 0.5, c[2] + 0.5],
        volume: 4.0,
        pitch: pitch as f32,
    });
}

#[derive(Debug)]
pub struct Chemical {
    radius: i32,
}

impl Chemical {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            radius: reach(14, grenade),
        }
    }
}

impl Blast for Chemical {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        cloud(w, self.radius, &CHEMICAL);
        Flow::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Body, Budget, Cell, Class, Ground, Pos};

    struct Still;

    impl Ground for Still {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            None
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

    fn body_at(id: u32, x: f64) -> Body {
        Body {
            id,
            pos: [x, 64.0, 0.0],
            size: [0.6, 1.8, 0.6],
            kind: "minecraft:zombie".into(),
            class: Class::Other,
            creative: false,
            living: true,
        }
    }

    #[test]
    fn grenade_halves_the_cube_and_rounds_down() {
        assert_eq!(reach(14, false), 14);
        assert_eq!(reach(14, true), 7);
        assert_eq!(reach(20, true), 10);
    }

    #[test]
    fn poisons_only_the_bodies_inside_the_cube() {
        let bodies = [body_at(1, 13.0), body_at(2, 15.0)];
        let mut ground = Still;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        cloud(&mut w, 14, &CHEMICAL);
        let poisoned: Vec<u32> = acts
            .iter()
            .filter_map(|a| match a {
                Act::Effect { body, name, .. } if *name == "rustbm:toxin" => Some(*body),
                _ => None,
            })
            .collect();
        assert_eq!(poisoned, vec![1]);
    }
}
