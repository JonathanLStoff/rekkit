//! The mining well (`TileMiningWell`): each operation turns the first non-pipe block below it into a mining pipe and hands over what it held.
//! The glue applies what `tick` returns; the domain never touches a world.

use crate::power::{self, Power};
use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};

const ID: &str = "buildcraft:mining_well";
/// MJ per operation (`TileMiningWell.doWork`, `useEnergy(25, 25, true)`), taken before the block below is checked.
const MJ_PER_OPERATION: f32 = 25.0;

/// What a block below the well is, as far as the well cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Below the world (`depth >= 0` fails): the well's floor.
    Floor,
    /// A mining pipe (`BuildCraftFactory.plainPipeBlock`): the well walks down through it.
    Pipe,
    /// Air or a fluid the well may change (`BlockUtil.canChangeBlock`), with nothing to hand over.
    Soft,
    /// A block the well may change; the glue hands over what it drops.
    Changeable,
    /// Bedrock, lava or oil (`canChangeBlock` is false): the well cannot change it.
    Unchangeable,
}

/// What the well asks of the world; the glue answers from the level.
pub trait Around {
    /// The game time.
    fn now(&self) -> i64;
    /// What the block at `pos` is; `Cell::Floor` for any position below the world.
    fn cell_at(&self, pos: BlockPos) -> Cell;
}

/// What the glue must do after a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// Turn `at` into a mining pipe. When `drops`, first hand over what stood there (`BlockUtil.getItemStackFromBlock`): an inventory, then a pipe, then the ground.
    Dig {
        at: BlockPos,
        drops: bool,
    },
    /// It cannot change the block below: it stops for good (`isDigging = false`) and the glue stops calling `tick`.
    Stop,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiningWell {
    /// The well's own block.
    pub pos: BlockPos,
    /// Cleared on `Stop`. Not saved, as in the original: a well that is loaded again digs again.
    #[serde(skip, default = "digging")]
    pub digging: bool,
    /// What came in from the power network; the glue keeps it apart, as Pump does.
    #[serde(skip)]
    pub power: Power,
}

fn digging() -> bool {
    true
}

impl MiningWell {
    /// A well at `pos`, digging.
    pub fn new(pos: BlockPos) -> Self {
        Self {
            pos,
            digging: true,
            power: Power::default(),
        }
    }

    /// One tick (`TileMiningWell.doWork`, which runs only while `isActive`): spend the power, walk down the pipes, act on the first other block.
    pub fn tick<W: Around>(&mut self, world: &W) -> Action {
        let now = world.now();
        let config = power::config(ID).expect("the mining well has a power config");
        let action = self.step(world);
        self.power.fade(&config, now);
        action
    }

    fn step<W: Around>(&mut self, world: &W) -> Action {
        if !self.digging {
            return Action::Nothing;
        }
        if self.power.spend(MJ_PER_OPERATION, MJ_PER_OPERATION) != MJ_PER_OPERATION {
            return Action::Nothing;
        }
        let BlockPos(x, y, z) = self.pos;
        let mut depth = y - 1;
        let mut cell = world.cell_at(BlockPos::new(x, depth, z));
        while cell == Cell::Pipe {
            depth -= 1;
            cell = world.cell_at(BlockPos::new(x, depth, z));
        }
        let at = BlockPos::new(x, depth, z);
        match cell {
            Cell::Soft => Action::Dig { at, drops: false },
            Cell::Changeable => Action::Dig { at, drops: true },
            // The loop leaves no pipe behind, so this is the floor or an unchangeable block.
            _ => {
                self.digging = false;
                Action::Stop
            }
        }
    }
}
