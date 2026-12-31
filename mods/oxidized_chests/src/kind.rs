#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Iron,
    Gold,
    Diamond,
    Copper,
    Silver,
    Crystal,
    Obsidian,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Iron,
        Kind::Gold,
        Kind::Diamond,
        Kind::Copper,
        Kind::Silver,
        Kind::Crystal,
        Kind::Obsidian,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Iron => "iron_chest",
            Kind::Gold => "gold_chest",
            Kind::Diamond => "diamond_chest",
            Kind::Copper => "copper_chest",
            Kind::Silver => "silver_chest",
            Kind::Crystal => "crystal_chest",
            Kind::Obsidian => "obsidian_chest",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Kind::Iron => "Iron Chest",
            Kind::Gold => "Gold Chest",
            Kind::Diamond => "Diamond Chest",
            Kind::Copper => "Copper Chest",
            Kind::Silver => "Silver Chest",
            Kind::Crystal => "Crystal Chest",
            Kind::Obsidian => "Obsidian Chest",
        }
    }

    pub fn columns(self) -> usize {
        match self {
            Kind::Diamond | Kind::Crystal | Kind::Obsidian => 12,
            _ => 9,
        }
    }

    pub fn rows(self) -> usize {
        match self {
            Kind::Iron => 6,
            Kind::Gold | Kind::Diamond | Kind::Crystal | Kind::Obsidian => 9,
            Kind::Copper => 5,
            Kind::Silver => 8,
        }
    }

    pub fn slots(self) -> usize {
        self.columns() * self.rows()
    }

    pub fn window(self) -> [f32; 2] {
        match self {
            Kind::Iron => [184.0, 202.0],
            Kind::Gold => [184.0, 256.0],
            Kind::Diamond | Kind::Crystal | Kind::Obsidian => [238.0, 256.0],
            Kind::Copper => [184.0, 184.0],
            Kind::Silver => [184.0, 238.0],
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}
