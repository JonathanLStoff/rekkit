//! The storage blocks: BatBox, MFE and MFSU (`TileEntityElectricBlock`).

use super::Buffer;
use serde::{Deserialize, Serialize};

/// Ticks a changed redstone output waits (`redstoneUpdateInhibit` starts at 5).
const INHIBIT: i32 = 5;

/// The three storage blocks (`TileEntityElectricBatBox`, `...MFE`, `...MFSU`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    BatBox,
    Mfe,
    Mfsu,
}

impl Kind {
    /// The `tier` argument of `super(tier, output, maxStorage)`.
    pub const fn tier(self) -> i32 {
        match self {
            Self::BatBox => 1,
            Self::Mfe => 2,
            Self::Mfsu => 3,
        }
    }

    /// The packet per tick (`output`).
    pub const fn output(self) -> i32 {
        match self {
            Self::BatBox => 32,
            Self::Mfe => 128,
            Self::Mfsu => 512,
        }
    }

    /// `maxStorage`.
    pub const fn capacity(self) -> i32 {
        match self {
            Self::BatBox => 40_000,
            Self::Mfe => 600_000,
            Self::Mfsu => 10_000_000,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:batbox" => Some(Self::BatBox),
            "inrustrialcraft_2:mfe" => Some(Self::Mfe),
            "inrustrialcraft_2:mfsu" => Some(Self::Mfsu),
            _ => None,
        }
    }
}

/// The redstone behaviour set by the wrench-less network event (`redstoneMode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedstoneMode {
    #[default]
    Nothing,
    EmitIfFull,
    EmitIfPartial,
    EmitIfEmpty,
    NoOutput,
    NoOutputUnlessFull,
}

impl RedstoneMode {
    /// `mode = (mode + 1) mod 6`.
    pub const fn next(self) -> Self {
        match self {
            Self::Nothing => Self::EmitIfFull,
            Self::EmitIfFull => Self::EmitIfPartial,
            Self::EmitIfPartial => Self::EmitIfEmpty,
            Self::EmitIfEmpty => Self::NoOutput,
            Self::NoOutput => Self::NoOutputUnlessFull,
            Self::NoOutputUnlessFull => Self::Nothing,
        }
    }

    /// The English message shown for the mode.
    pub const fn text(self) -> &'static str {
        match self {
            Self::Nothing => "Redstone Behavior: Nothing",
            Self::EmitIfFull => "Redstone Behavior: Emit if full",
            Self::EmitIfPartial => "Redstone Behavior: Emit if partially filled",
            Self::EmitIfEmpty => "Redstone Behavior: Emit if empty",
            Self::NoOutput => "Redstone Behavior: Do not output energy",
            Self::NoOutputUnlessFull => "Redstone Behavior: Do not output energy unless full",
        }
    }
}

/// The saved state of one storage block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storage {
    pub energy: i32,
    pub mode: RedstoneMode,
    /// `isEmittingRedstone`.
    pub emits_redstone: bool,
    /// Ticks left before a changed redstone output is accepted.
    pub inhibit: i32,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            energy: 0,
            mode: RedstoneMode::default(),
            emits_redstone: false,
            inhibit: INHIBIT,
        }
    }
}

impl Storage {
    /// What the net sees of it.
    pub fn buffer(&self, kind: Kind) -> Buffer {
        Buffer {
            energy: self.energy,
            capacity: kind.capacity(),
            max_in: kind.output(),
            over: kind.output() - 1,
        }
    }

    /// The emit gate of a tick (step 3). `powered` is the redstone input.
    pub fn may_emit(&self, kind: Kind, powered: bool) -> bool {
        if self.energy < kind.output() {
            return false;
        }
        match self.mode {
            RedstoneMode::NoOutput => !powered,
            RedstoneMode::NoOutputUnlessFull => !powered || self.energy >= kind.capacity(),
            _ => true,
        }
    }

    /// `energy -= output - event.amount`: `consumed` is what the net took.
    pub fn sent(&mut self, consumed: i32) {
        self.energy -= consumed;
    }

    /// The redstone output the mode asks for, before the debounce.
    fn wants_redstone(&self, kind: Kind) -> bool {
        let (energy, output, capacity) = (self.energy, kind.output(), kind.capacity());
        match self.mode {
            RedstoneMode::Nothing | RedstoneMode::NoOutput | RedstoneMode::NoOutputUnlessFull => {
                false
            }
            RedstoneMode::EmitIfFull => energy >= capacity,
            RedstoneMode::EmitIfPartial => energy > output && energy < capacity,
            RedstoneMode::EmitIfEmpty => energy < output,
        }
    }

    /// The debounced redstone output of a tick: a new value takes effect after six ticks in a row.
    /// Returns true when the output changed (`updateRedstone` of `shouldEmitRedstone`).
    pub fn update_redstone(&mut self, kind: Kind) -> bool {
        let wanted = self.wants_redstone(kind);
        if wanted == self.emits_redstone {
            self.inhibit = INHIBIT;
            return false;
        }
        if self.inhibit > 0 {
            self.inhibit -= 1;
            return false;
        }
        self.emits_redstone = wanted;
        self.inhibit = INHIBIT;
        true
    }
}

/// EU of a non-electric fuel item; the caller takes it only when it fits (`energy + v <= maxStorage`).
pub fn fuel_value(item_id: &str) -> Option<i32> {
    match item_id {
        "minecraft:redstone" => Some(500),
        "inrustrialcraft_2:single_use_battery" => Some(1_000),
        _ => None,
    }
}
