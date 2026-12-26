//! The transformers (`TileEntityTransformer`): step down when unpowered, step up when powered.

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use super::Buffer;

/// The three transformers (`TileEntityTransformerLV`, `...MV`, `...HV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Lv,
    Mv,
    Hv,
}

impl Kind {
    /// `lowOutput`.
    pub const fn low(self) -> i32 {
        match self {
            Self::Lv => 32,
            Self::Mv => 128,
            Self::Hv => 512,
        }
    }

    /// `highOutput`.
    pub const fn high(self) -> i32 {
        match self {
            Self::Lv => 128,
            Self::Mv => 512,
            Self::Hv => 2048,
        }
    }

    /// `maxStorage`.
    pub const fn capacity(self) -> i32 {
        match self {
            Self::Lv => 256,
            Self::Mv => 1024,
            Self::Hv => 4096,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:lv_transformer" => Some(Self::Lv),
            "inrustrialcraft_2:mv_transformer" => Some(Self::Mv),
            "inrustrialcraft_2:hv_transformer" => Some(Self::Hv),
            _ => None,
        }
    }
}

/// The saved state of one transformer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transformer {
    pub energy: i32,
    /// The redstone state (`redstone`), read every tick.
    pub powered: bool,
}

impl Transformer {
    /// `getMaxSafeInput`: `low` when powered; `high` when not, and unlimited for HV.
    pub fn max_safe_input(&self, kind: Kind) -> i32 {
        if self.powered {
            kind.low()
        } else if kind == Kind::Hv {
            i32::MAX
        } else {
            kind.high()
        }
    }

    /// What the net sees of it.
    pub fn buffer(&self, kind: Kind) -> Buffer {
        Buffer {
            energy: self.energy,
            capacity: kind.capacity(),
            max_in: self.max_safe_input(kind),
            over: kind.high() - 1,
        }
    }

    /// (packet size, most packets per tick): one high packet when powered, up to four low ones when not.
    pub fn packets(&self, kind: Kind) -> (i32, u32) {
        if self.powered {
            (kind.high(), 1)
        } else {
            (kind.low(), 4)
        }
    }

    /// The source event's gate: the buffer holds a whole packet.
    pub fn may_emit(&self, kind: Kind) -> bool {
        self.energy >= self.packets(kind).0
    }

    /// `energy -= packet - event.amount`: `consumed` is what the net took.
    pub fn sent(&mut self, consumed: i32) {
        self.energy -= consumed;
    }

    /// Whether `side` is an input face: the facing side when unpowered, the other five when powered.
    pub fn accepts(&self, facing: Direction, side: Direction) -> bool {
        if self.powered {
            side != facing
        } else {
            side == facing
        }
    }

    /// Whether `side` is an output face: the other five when unpowered, the facing side when powered.
    pub fn emits(&self, facing: Direction, side: Direction) -> bool {
        if self.powered {
            side == facing
        } else {
            side != facing
        }
    }
}
