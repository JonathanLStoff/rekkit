//! Thermal Rustpansion energy cells as pure rules: RF storage with six side modes. The caller moves
//! the RF between cells and neighbours: it asks [`Cell::offer`] and [`Cell::receive_from`], then
//! reports the amount with [`Cell::sent`].

use rekkit_core::energy::RfBuffer;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::machine::Redstone;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellTier {
    Creative,
    Basic,
    Hardened,
    Reinforced,
    Resonant,
}

impl CellTier {
    /// `TileCell.CAPACITY`. Creative is "infinite", stored as the largest value.
    pub const fn capacity(self) -> u64 {
        match self {
            Self::Creative => u64::MAX,
            Self::Basic => 400_000,
            Self::Hardened => 2_000_000,
            Self::Reinforced => 20_000_000,
            Self::Resonant => 80_000_000,
        }
    }

    /// `MAX_SEND` and `MAX_RECEIVE`, equal in every tier.
    pub const fn max_transfer(self) -> u64 {
        match self {
            Self::Creative => 100_000,
            Self::Basic => 200,
            Self::Hardened => 800,
            Self::Reinforced => 8_000,
            Self::Resonant => 32_000,
        }
    }
}

/// Side modes: 0 not connected, 1 output (extracts), 2 input (accepts).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SideMode {
    #[default]
    Off,
    Output,
    Input,
}

impl SideMode {
    /// `incrSide`: Off, Output, Input, then Off again.
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Output,
            Self::Output => Self::Input,
            Self::Input => Self::Off,
        }
    }

    /// `decrSide`: the reverse of [`SideMode::next`].
    pub const fn prev(self) -> Self {
        match self {
            Self::Off => Self::Input,
            Self::Output => Self::Off,
            Self::Input => Self::Output,
        }
    }
}

/// What a cell keeps in its item when it is broken, and is rebuilt from when placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellItem {
    pub energy: u64,
    pub send: u64,
    pub receive: u64,
    pub sides: [SideMode; 6],
    pub redstone: Redstone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub tier: CellTier,
    /// Stored RF. `max_extract_rf` is the send setting, `max_receive_rf` the receive setting.
    pub energy: RfBuffer,
    /// Indexed by [`Direction`] as `usize`: 0 is down.
    pub sides: [SideMode; 6],
    pub redstone: Redstone,
}

impl Cell {
    /// A new cell: full send and receive, the default sides, redstone control low.
    pub fn new(tier: CellTier) -> Self {
        let sides = if tier == CellTier::Creative {
            [SideMode::Output; 6]
        } else {
            [
                SideMode::Output,
                SideMode::Input,
                SideMode::Input,
                SideMode::Input,
                SideMode::Input,
                SideMode::Input,
            ]
        };
        Self::from_item(
            tier,
            CellItem {
                energy: 0,
                send: tier.max_transfer(),
                receive: tier.max_transfer(),
                sides,
                redstone: Redstone::Low,
            },
        )
    }

    /// Place a cell from its item. Values are clamped to the tier; creative is always full.
    pub fn from_item(tier: CellTier, item: CellItem) -> Self {
        let capacity = tier.capacity();
        let max = tier.max_transfer();
        let stored = if tier == CellTier::Creative {
            capacity
        } else {
            item.energy.min(capacity)
        };
        Self {
            tier,
            energy: RfBuffer {
                stored_rf: stored,
                capacity_rf: capacity,
                max_receive_rf: item.receive.min(max),
                max_extract_rf: item.send.min(max),
            },
            sides: item.sides,
            redstone: item.redstone,
        }
    }

    /// What the item keeps when the cell is broken: energy, both settings, sides and redstone.
    pub fn to_item(&self) -> CellItem {
        CellItem {
            // A creative cell is full when placed, so its item keeps no energy.
            energy: if self.tier == CellTier::Creative {
                0
            } else {
                self.energy.stored_rf
            },
            send: self.energy.max_extract_rf,
            receive: self.energy.max_receive_rf,
            sides: self.sides,
            redstone: self.redstone,
        }
    }

    /// `receiveEnergy`: accepts from a neighbour through an input side. Returns RF taken.
    /// A creative cell takes up to its receive setting and stores none.
    pub fn receive_from(&mut self, side: Direction, amount: u64, simulate: bool) -> u64 {
        if self.sides[side as usize] != SideMode::Input {
            return 0;
        }
        if self.tier == CellTier::Creative {
            return amount.min(self.energy.max_receive_rf);
        }
        self.energy.receive(amount, simulate)
    }

    /// RF this cell can push out of an output side this tick: stored, capped by the send setting.
    pub fn offer(&self, side: Direction) -> u64 {
        if self.sides[side as usize] != SideMode::Output {
            return 0;
        }
        self.energy.stored_rf.min(self.energy.max_extract_rf)
    }

    /// Remove what the neighbour accepted from the last offer. A creative cell never empties.
    pub fn sent(&mut self, accepted: u64) {
        if self.tier != CellTier::Creative {
            self.energy.extract(accepted, false);
        }
    }

    /// Set the send setting, within 0 and the tier's maximum.
    pub fn set_send(&mut self, amount: u64) {
        self.energy.max_extract_rf = amount.min(self.tier.max_transfer());
    }

    /// Set the receive setting, within 0 and the tier's maximum.
    pub fn set_receive(&mut self, amount: u64) {
        self.energy.max_receive_rf = amount.min(self.tier.max_transfer());
    }

    /// Step one side's mode: forward is the click, backward the right click.
    pub fn cycle_side(&mut self, side: Direction, forward: bool) {
        let mode = &mut self.sides[side as usize];
        *mode = if forward { mode.next() } else { mode.prev() };
    }

    /// 0-8: the charge sprite on the front face and the light level, `min(8, stored scaled to 9)`.
    pub fn charge_level(&self) -> u8 {
        let level = u128::from(self.energy.stored_rf)
            .saturating_mul(9)
            .checked_div(u128::from(self.energy.capacity_rf))
            .unwrap_or(0)
            .min(8);
        u8::try_from(level).unwrap_or(8)
    }
}
