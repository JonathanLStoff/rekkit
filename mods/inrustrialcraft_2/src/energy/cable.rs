//! `TileEntityCable`: the thirteen cables, their colour and foam.

use rekkit_core::frequency::DyeColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Copper,
    BareCopper,
    Gold,
    InsulatedGold,
    DoubleGold,
    Hv,
    InsulatedHv,
    DoubleHv,
    QuadrupleHv,
    GlassFibre,
    UltraLowCurrent,
    Detector,
    Splitter,
}

/// What a cable does to the packets in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// EU lost a block.
    pub loss: f64,
    /// Its width, in sixteenths of a block.
    pub thickness: u8,
    /// A bigger packet shocks who stands near.
    pub insulation: i32,
    /// A packet this big melts it.
    pub melts_at: i32,
}

impl Kind {
    pub const ALL: [Self; 13] = [
        Self::Copper,
        Self::BareCopper,
        Self::Gold,
        Self::InsulatedGold,
        Self::DoubleGold,
        Self::Hv,
        Self::InsulatedHv,
        Self::DoubleHv,
        Self::QuadrupleHv,
        Self::GlassFibre,
        Self::UltraLowCurrent,
        Self::Detector,
        Self::Splitter,
    ];

    /// The block's name, without the mod's.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Copper => "insulated_copper_cable",
            Self::BareCopper => "uninsulated_copper_cable",
            Self::Gold => "gold_cable",
            Self::InsulatedGold => "insulated_gold_cable",
            Self::DoubleGold => "double_insulated_gold_cable",
            Self::Hv => "hv_cable",
            Self::InsulatedHv => "insulated_hv_cable",
            Self::DoubleHv => "double_insulated_hv_cable",
            Self::QuadrupleHv => "quadruple_insulated_hv_cable",
            Self::GlassFibre => "glass_fibre_cable",
            Self::UltraLowCurrent => "ultra_low_current_cable",
            Self::Detector => "eu_detector_cable",
            Self::Splitter => "eu_splitter_cable",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("inrustrialcraft_2:")?;
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub const fn numbers(self) -> Numbers {
        /// More than any packet.
        const SAFE: i32 = 9001;
        let (loss, thickness, insulation, melts_at) = match self {
            Self::Copper => (0.2, 6, 32, 33),
            Self::BareCopper => (0.3, 4, 8, 33),
            Self::Gold => (0.5, 3, 8, 129),
            Self::InsulatedGold => (0.45, 5, 32, 129),
            Self::DoubleGold => (0.4, 6, 128, 129),
            Self::Hv => (1.0, 6, 0, 2049),
            Self::InsulatedHv => (0.95, 8, 128, 2049),
            Self::DoubleHv => (0.9, 10, 512, 2049),
            Self::QuadrupleHv => (0.8, 12, SAFE, 2049),
            Self::GlassFibre => (0.025, 4, SAFE, 513),
            Self::UltraLowCurrent => (0.025, 5, 3, 6),
            Self::Detector | Self::Splitter => (0.5, 8, SAFE, 2049),
        };
        Numbers {
            loss,
            thickness,
            insulation,
            melts_at,
        }
    }

    /// `tryAddInsulation`: what one more rubber makes of it.
    pub const fn insulated(self) -> Option<Self> {
        Some(match self {
            Self::BareCopper => Self::Copper,
            Self::Gold => Self::InsulatedGold,
            Self::InsulatedGold => Self::DoubleGold,
            Self::Hv => Self::InsulatedHv,
            Self::InsulatedHv => Self::DoubleHv,
            Self::DoubleHv => Self::QuadrupleHv,
            _ => return None,
        })
    }

    /// `tryRemoveInsulation`: what the cutter leaves of it.
    pub const fn stripped(self) -> Option<Self> {
        Some(match self {
            Self::Copper => Self::BareCopper,
            Self::InsulatedGold => Self::Gold,
            Self::DoubleGold => Self::InsulatedGold,
            Self::InsulatedHv => Self::Hv,
            Self::DoubleHv => Self::InsulatedHv,
            Self::QuadrupleHv => Self::DoubleHv,
            _ => return None,
        })
    }

    /// Whether a painter colours it when no foam covers it (`changeColor`).
    pub const fn takes_paint(self) -> bool {
        !matches!(
            self,
            Self::BareCopper
                | Self::Gold
                | Self::Hv
                | Self::UltraLowCurrent
                | Self::Detector
                | Self::Splitter
        )
    }
}

/// `canInteractWithCable`: two cables join unless they are painted differently.
pub fn join(one: Option<DyeColor>, other: Option<DyeColor>) -> bool {
    one.is_none() || other.is_none() || one == other
}
