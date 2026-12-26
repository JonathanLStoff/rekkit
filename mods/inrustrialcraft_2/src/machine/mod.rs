//! The electric machines that work on items (`TileEntityElectricMachine` and its subclasses):
//! the kinds with their constructor defaults, the slots and the loop sounds. `electric` is the
//! tick, `upgrades` the overclocker, transformer and storage rates.

pub mod canner;
pub mod electric;
pub mod furnaces;
pub mod matter;
pub mod recipes;
pub mod upgrades;

use std::ops::Range;

use rekkit_core::side::Direction;

/// The five electric machines here, with the defaults of their constructors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    ElectricFurnace,
    Macerator,
    Extractor,
    Compressor,
    Recycler,
}

impl Kind {
    /// The title (`b()`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::ElectricFurnace => "Electric Furnace",
            Self::Macerator => "Macerator",
            Self::Extractor => "Extractor",
            Self::Compressor => "Compressor",
            Self::Recycler => "Recycler",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:electric_furnace" => Some(Self::ElectricFurnace),
            "inrustrialcraft_2:macerator" => Some(Self::Macerator),
            "inrustrialcraft_2:extractor" => Some(Self::Extractor),
            "inrustrialcraft_2:compressor" => Some(Self::Compressor),
            "inrustrialcraft_2:recycler" => Some(Self::Recycler),
            _ => None,
        }
    }

    /// `defaultEnergyConsume`: EU per tick (`e` in the constructor).
    pub const fn eu_per_tick(self) -> i32 {
        match self {
            Self::ElectricFurnace => 3,
            Self::Macerator | Self::Extractor | Self::Compressor => 2,
            Self::Recycler => 1,
        }
    }

    /// `defaultOperationLength`: ticks per operation.
    pub const fn length(self) -> i32 {
        match self {
            Self::ElectricFurnace => 130,
            Self::Macerator | Self::Extractor | Self::Compressor => 400,
            Self::Recycler => 45,
        }
    }

    /// `defaultMaxInput`: the same for all five.
    pub const fn max_in(self) -> i32 {
        32
    }

    /// The loop played while working (`getStartSoundFile`).
    pub const fn start_sound(self) -> &'static str {
        match self {
            Self::ElectricFurnace => "Machines/Electro Furnace/ElectroFurnaceLoop.ogg",
            Self::Macerator => "Machines/MaceratorOp.ogg",
            Self::Extractor => "Machines/ExtractorOp.ogg",
            Self::Compressor => "Machines/CompressorOp.ogg",
            Self::Recycler => "Machines/RecyclerOp.ogg",
        }
    }

    /// Played on an interrupt (`getInterruptSoundFile`); none for the furnace.
    pub const fn interrupt_sound(self) -> Option<&'static str> {
        match self {
            Self::ElectricFurnace => None,
            _ => Some("Machines/InterruptOne.ogg"),
        }
    }
}

/// What the hook plays for the loop (`onNetworkEvent` 0, 1, 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// Event 0: start the loop.
    Start,
    /// Event 1: stop the loop and play the interrupt sound.
    Interrupt,
    /// Event 2: stop the loop.
    Finish,
}

/// Slot indexes: `0` input, `1` charge, `2` output, `3..7` upgrades.
pub const INPUT: usize = 0;
pub const POWER: usize = 1;
pub const OUTPUT: usize = 2;
pub const UPGRADES: Range<usize> = 3..7;
pub const SLOT_COUNT: usize = 7;

/// The slot a side reaches (`getStartInventorySide`): input from UP, charge from DOWN,
/// output from any horizontal side. The upgrade slots are not exposed.
pub const fn side_slot(side: Direction) -> usize {
    match side {
        Direction::Up => INPUT,
        Direction::Down => POWER,
        Direction::North | Direction::South | Direction::East | Direction::West => OUTPUT,
    }
}
