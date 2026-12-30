//! Advanced Machines' rules without the engine: `hooks/` calls them on the world.

pub mod machine;
pub mod supplement;

use std::ops::Range;

use rekkit_core::eu::recipes::List;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Machine {
    RotaryMacerator,
    SingularityCompressor,
    CentrifugeExtractor,
}

/// Every machine, by the name of its block.
pub const MACHINES: [(&str, Machine); 3] = [
    ("rotary_macerator", Machine::RotaryMacerator),
    ("singularity_compressor", Machine::SingularityCompressor),
    ("centrifuge_extractor", Machine::CentrifugeExtractor),
];

impl Machine {
    /// None for a block that is not this mod's.
    pub fn from_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("advanced_machines:")?;
        MACHINES
            .iter()
            .find(|(id, _)| *id == name)
            .map(|(_, machine)| *machine)
    }
    pub const INPUT: usize = 0;

    /// Where the screen shows the battery.
    pub const CHARGE: usize = 1;

    /// The slot the machine takes energy from. The Rotary Macerator's does nothing in the original
    /// (open question 1 of the outline).
    pub const fn charge_slot(self) -> Option<usize> {
        match self {
            Self::RotaryMacerator => None,
            Self::SingularityCompressor | Self::CentrifugeExtractor => Some(Self::CHARGE),
        }
    }

    pub const fn outputs(self) -> Range<usize> {
        match self {
            Self::RotaryMacerator => 2..4,
            Self::SingularityCompressor => 2..3,
            Self::CentrifugeExtractor => 2..5,
        }
    }

    /// The four slots after the outputs.
    pub const fn upgrades(self) -> Range<usize> {
        let first = self.outputs().end;
        first..first + 4
    }

    pub const fn supplement(self) -> Option<usize> {
        match self {
            Self::RotaryMacerator => Some(8),
            Self::SingularityCompressor | Self::CentrifugeExtractor => None,
        }
    }

    pub const fn slot_count(self) -> usize {
        match self {
            Self::SingularityCompressor => 7,
            Self::RotaryMacerator | Self::CentrifugeExtractor => 9,
        }
    }

    pub const fn recipes(self) -> List {
        match self {
            Self::RotaryMacerator => List::Macerator,
            Self::SingularityCompressor => List::Compressor,
            Self::CentrifugeExtractor => List::Extractor,
        }
    }
}
