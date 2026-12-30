use super::chemical::{cloud, reach, Dose};
use super::{Act, Blast, Flow, World};

pub const CONTAGIOUS: [Dose; 4] = [
    Dose {
        name: "rustbm:virus",
        ticks: 900,
    },
    Dose {
        name: "minecraft:blindness",
        ticks: 300,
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

pub(super) fn mutate(w: &mut World<'_>, radius: i32) {
    let c = w.center;
    let r = f64::from(radius);
    for body in w.bodies.iter().filter(|b| b.touches(c, r)) {
        if let Some(to) = crate::effects::swapped_kind(&body.kind) {
            w.acts.push(Act::Swap { body: body.id, to });
        }
    }
}

#[derive(Debug)]
pub struct Contagious {
    radius: i32,
}

impl Contagious {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            radius: reach(20, grenade),
        }
    }
}

impl Blast for Contagious {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        cloud(w, self.radius, &CONTAGIOUS);
        mutate(w, self.radius);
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

    fn body_at(id: u32, x: f64, kind: &str) -> Body {
        Body {
            id,
            pos: [x, 64.0, 0.0],
            size: [0.6, 1.8, 0.6],
            kind: kind.into(),
            class: Class::Other,
            creative: false,
            living: true,
        }
    }

    #[test]
    fn mutation_swaps_pigs_and_villagers_in_the_cube() {
        let bodies = [
            body_at(1, 3.0, "minecraft:pig"),
            body_at(2, 4.0, "minecraft:villager"),
            body_at(3, 5.0, "minecraft:zombie"),
            body_at(4, 30.0, "minecraft:pig"),
        ];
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
        mutate(&mut w, 20);
        assert_eq!(
            acts,
            vec![
                Act::Swap {
                    body: 1,
                    to: "minecraft:zombified_piglin",
                },
                Act::Swap {
                    body: 2,
                    to: "minecraft:zombie",
                }
            ]
        );
    }
}
