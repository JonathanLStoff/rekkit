use super::{contagious, Act, Blast, Flow, Ground, World};

const DECAY_LAND: &str = "rustbm:radioactive_block";

const GRASS: &str = "minecraft:grass_block";

const SAND: &str = "minecraft:sand";

const STONE: &str = "minecraft:stone";

const TALL_GRASS: &str = "minecraft:short_grass";

const FERN: &str = "minecraft:fern";

const TILLED: &str = "minecraft:farmland";

const COBBLESTONE: &str = "minecraft:cobblestone";

const AIR: &str = "minecraft:air";

fn is_target(id: &str) -> bool {
    matches!(id, GRASS | SAND | STONE | TALL_GRASS | FERN | TILLED) || id.ends_with("_leaves")
}

fn next_id(id: &str, ground: &mut dyn Ground) -> Option<&'static str> {
    if id == GRASS || id == SAND {
        (ground.random() > 0.9).then_some(DECAY_LAND)
    } else if id == STONE {
        (ground.random() > 0.97).then_some(DECAY_LAND)
    } else if id.ends_with("_leaves") {
        Some(AIR)
    } else if id == TALL_GRASS || id == FERN {
        Some(if ground.random() * 100.0 > 50.0 {
            COBBLESTONE
        } else {
            AIR
        })
    } else {
        Some(DECAY_LAND)
    }
}

fn offset(i: usize, side: usize, radius: i32) -> [i32; 3] {
    [
        (i / (side * side)) as i32 - radius,
        ((i / side) % side) as i32 - radius,
        (i % side) as i32 - radius,
    ]
}

#[derive(Debug)]
pub struct Decay {
    radius: i32,

    cursor: usize,
}

impl Decay {
    #[must_use]
    pub fn new(radius: i32) -> Self {
        Self { radius, cursor: 0 }
    }
}

impl Blast for Decay {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        let centre = w.center.map(|k| k.floor() as i32);
        let side = (2 * self.radius).max(0) as usize;
        while self.cursor < side.pow(3) {
            let o = offset(self.cursor, side, self.radius);
            if o.iter().map(|k| k * k).sum::<i32>() > self.radius * self.radius {
                self.cursor += 1;
                continue;
            }
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let pos = [centre[0] + o[0], centre[1] + o[1], centre[2] + o[2]];
            if let Some(cell) = w.ground.block(pos) {
                if is_target(&cell.id) {
                    if w.budget.blocks == 0 {
                        return Flow::Pause;
                    }
                    if let Some(to) = next_id(&cell.id, &mut *w.ground) {
                        w.budget.blocks -= 1;
                        w.acts.push(Act::Set { pos, id: to.into() });
                    }
                }
            }
            self.cursor += 1;
        }
        Flow::Done
    }
}

#[derive(Debug)]
pub struct Mutation {
    radius: i32,
}

impl Mutation {
    #[must_use]
    pub fn new(radius: i32) -> Self {
        Self { radius }
    }
}

impl Blast for Mutation {
    fn reach(&self) -> f64 {
        f64::from(self.radius)
    }

    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        contagious::mutate(w, self.radius);
        Flow::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Cell, Pos};

    struct Fixed(f64);

    impl Ground for Fixed {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            None
        }

        fn random(&mut self) -> f64 {
            self.0
        }

        fn exposure(&self, _body: u32) -> f64 {
            1.0
        }

        fn height(&self) -> (i32, i32) {
            (-64, 320)
        }
    }

    #[test]
    fn grass_decays_only_above_ninety_per_cent_and_leaves_always_go() {
        assert_eq!(next_id(GRASS, &mut Fixed(0.95)), Some(DECAY_LAND));
        assert_eq!(next_id(GRASS, &mut Fixed(0.5)), None);
        assert_eq!(next_id("minecraft:oak_leaves", &mut Fixed(0.0)), Some(AIR));
    }
}
