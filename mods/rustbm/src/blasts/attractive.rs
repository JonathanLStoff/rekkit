use super::repulsive::Shove;
use super::{Blast, Flow, World};

#[derive(Debug)]
pub struct Attractive(Shove);

impl Attractive {
    #[must_use]
    pub fn new() -> Self {
        Self(Shove::new(true))
    }
}

impl Default for Attractive {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Attractive {
    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        self.0.step(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::repulsive::{shove, PUSH_RADIUS};
    use crate::blasts::{Act, Body, Budget, Class, Ground, Pos};

    struct Empty;

    impl Ground for Empty {
        fn block(&self, _pos: Pos) -> Option<crate::blasts::Cell> {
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

    #[test]
    fn pulls_in_by_two_at_ten_blocks() {
        let bodies = [Body {
            id: 1,
            pos: [10.0, 64.0, 0.0],
            size: [0.6, 1.8, 0.6],
            kind: "minecraft:zombie".into(),
            class: Class::Other,
            creative: false,
            living: true,
        }];
        let mut ground = Empty;
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &bodies,
            acts: &mut acts,
            budget: &mut budget,
        };
        shove(&mut w, PUSH_RADIUS, true);
        assert_eq!(
            acts,
            vec![Act::Push {
                body: 1,
                motion: [-2.0, 0.0, 0.0]
            }]
        );
    }
}
