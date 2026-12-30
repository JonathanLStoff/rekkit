pub mod distributor;
pub mod filter;
pub mod network;
pub mod screens;

pub use rekkit_core::pipe::connect::{Family, Material, Neighbour, Pipe};
pub use rekkit_core::side::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    ItemsTeleport,
    LiquidsTeleport,
    PowerTeleport,
    Distributor,
    AdvancedWood,
    AdvancedInsertion,
    ItemsRedstone,
    LiquidsRedstone,
}

pub const PIPES: [(&str, Kind); 8] = [
    ("pipe_items_teleport", Kind::ItemsTeleport),
    ("pipe_liquids_teleport", Kind::LiquidsTeleport),
    ("pipe_power_teleport", Kind::PowerTeleport),
    ("pipe_items_distributor", Kind::Distributor),
    ("pipe_items_advanced_wood", Kind::AdvancedWood),
    ("pipe_items_advanced_insertion", Kind::AdvancedInsertion),
    ("pipe_items_redstone", Kind::ItemsRedstone),
    ("pipe_liquids_redstone", Kind::LiquidsRedstone),
];

impl Kind {
    pub fn from_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("additional_pipes:")?;
        PIPES
            .iter()
            .find(|(id, _)| *id == name)
            .map(|(_, kind)| *kind)
    }

    pub const fn teleports(self) -> bool {
        matches!(
            self,
            Self::ItemsTeleport | Self::LiquidsTeleport | Self::PowerTeleport
        )
    }

    pub const fn acts_as(self) -> Pipe {
        let (family, material) = match self {
            Self::ItemsTeleport | Self::Distributor => (Family::Items, Material::Iron),
            Self::LiquidsTeleport => (Family::Liquids, Material::Iron),
            Self::PowerTeleport => (Family::Power, Material::Iron),
            Self::AdvancedWood => (Family::Items, Material::Wood),
            Self::AdvancedInsertion | Self::ItemsRedstone => (Family::Items, Material::Stone),
            Self::LiquidsRedstone => (Family::Liquids, Material::Gold),
        };
        Pipe { family, material }
    }
}
