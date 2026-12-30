use super::sonic::{Numbers, Wave};
use super::{Act, Blast, Cell, Flow, World};

const BEDROCK: &str = "minecraft:bedrock";

const AIR: &str = "minecraft:air";

const CLEAR_SIDE: i32 = 48;

const CLEAR_RESISTANCE: f32 = 70.0;

pub const NUMBERS: Numbers = Numbers {
    side: 12,
    power: 70.0,
    radius: 12.0,
    spawn: 0.2,
    lift: 4.0,
    sound: "rustbm:hypersonic",
    volume: 6.0,
    pitch: 0.9,
    spread: 0.1,
};

fn clears(cell: &Cell) -> bool {
    !cell.air
        && !cell.fluid
        && cell.id != BEDROCK
        && (cell.resistance > CLEAR_RESISTANCE
            || cell.id.ends_with("glass")
            || cell.id.ends_with("glass_pane"))
}

#[derive(Debug)]
pub struct Hypersonic {
    wave: Wave,

    clear: i32,
}

impl Hypersonic {
    #[must_use]
    pub fn new() -> Self {
        Self {
            wave: Wave::new(NUMBERS),
            clear: 0,
        }
    }

    fn prepare(&mut self, w: &mut World<'_>) -> Flow {
        if self.clear_cube(w) == Flow::Pause {
            return Flow::Pause;
        }
        self.wave.fire(w)
    }

    fn clear_cube(&mut self, w: &mut World<'_>) -> Flow {
        let origin = w.center.map(|k| k.floor() as i32 - CLEAR_SIDE / 2);
        let side = CLEAR_SIDE;
        while self.clear < side.pow(3) {
            if w.budget.cells == 0 {
                return Flow::Pause;
            }
            w.budget.cells -= 1;
            let i = self.clear;
            let pos = [
                origin[0] + i / (side * side),
                origin[1] + (i / side) % side,
                origin[2] + i % side,
            ];
            if let Some(cell) = w.ground.block(pos) {
                if clears(&cell) {
                    if w.budget.blocks == 0 {
                        return Flow::Pause;
                    }
                    w.budget.blocks -= 1;
                    w.acts.push(Act::Set {
                        pos,
                        id: AIR.into(),
                    });
                }
            }
            self.clear += 1;
        }
        Flow::Again
    }
}

impl Default for Hypersonic {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Hypersonic {
    fn interval(&self) -> u32 {
        4
    }

    fn start(&mut self, w: &mut World<'_>) {
        let _ = self.prepare(w);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.prepare(w) == Flow::Pause {
            return Flow::Pause;
        }
        self.wave.step(w, call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Budget, Ground, Pos, BLOCK_BUDGET};

    struct Solid(Cell);

    impl Ground for Solid {
        fn block(&self, _pos: Pos) -> Option<Cell> {
            Some(self.0.clone())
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

    fn block(id: &str, resistance: f32, fluid: bool) -> Cell {
        Cell {
            id: id.into(),
            resistance,
            hardness: 1.0,
            solid: !fluid,
            fluid,
            air: false,
        }
    }

    #[test]
    fn clears_glass_and_hard_blocks_only() {
        assert!(clears(&block("minecraft:glass", 0.3, false)));
        assert!(clears(&block("minecraft:obsidian", 1200.0, false)));
        assert!(!clears(&block("minecraft:stone", 6.0, false)));
        assert!(!clears(&block("minecraft:bedrock", 3600000.0, false)));
        assert!(!clears(&block("minecraft:water", 100.0, true)));
    }

    #[test]
    fn clear_pauses_when_the_block_budget_runs_out() {
        let mut ground = Solid(block("minecraft:obsidian", 1200.0, false));
        let mut acts = Vec::new();
        let mut budget = Budget::default();
        let mut w = World {
            center: [0.0, 64.0, 0.0],
            ground: &mut ground,
            bodies: &[],
            acts: &mut acts,
            budget: &mut budget,
        };
        assert_eq!(Hypersonic::new().step(&mut w, 0), Flow::Pause);
        assert_eq!(acts.len(), BLOCK_BUDGET as usize);
    }
}
