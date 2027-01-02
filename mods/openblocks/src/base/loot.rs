use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chest {
    Dungeon,
    Mineshaft,
    Blacksmith,
    Bonus,
}

impl Chest {
    pub fn of(table: &str) -> Option<Self> {
        Some(match table {
            "minecraft:chests/simple_dungeon" => Self::Dungeon,
            "minecraft:chests/abandoned_mineshaft" => Self::Mineshaft,
            "minecraft:chests/village/village_weaponsmith" => Self::Blacksmith,
            "minecraft:chests/spawn_bonus_chest" => Self::Bonus,
            _ => return None,
        })
    }

    const fn draws(self) -> (RangeInclusive<i32>, u32) {
        match self {
            Self::Dungeon => (8..=8, 120),
            Self::Mineshaft => (8..=11, 80),
            Self::Blacksmith => (3..=8, 94),
            Self::Bonus => (10..=10, 64),
        }
    }

    pub fn chance(self, weight: u32, ours: u32) -> f64 {
        let (draws, list) = self.draws();
        let missed = 1.0 - f64::from(weight) / f64::from(list + ours);
        let counts = f64::from(draws.end() - draws.start() + 1);
        1.0 - draws.map(|n| missed.powi(n)).sum::<f64>() / counts
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    DonationStation,
    SonicGlasses,
    TechnicolorGlasses,
    PaintBrush,
    Stencil,
}

impl Thing {
    pub const ALL: [Self; 5] = [
        Self::DonationStation,
        Self::SonicGlasses,
        Self::TechnicolorGlasses,
        Self::PaintBrush,
        Self::Stencil,
    ];

    pub fn is_in(self, chest: Chest) -> bool {
        match self {
            Self::SonicGlasses => chest == Chest::Dungeon,
            Self::PaintBrush => true,
            _ => matches!(chest, Chest::Dungeon | Chest::Mineshaft),
        }
    }
}

pub const WEIGHT: u32 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_is_in_its_own_chests() {
        let things = |table: &str| {
            let chest = Chest::of(table).unwrap();
            Thing::ALL.map(|thing| thing.is_in(chest))
        };
        assert_eq!(things("minecraft:chests/simple_dungeon"), [true; 5]);
        assert_eq!(
            things("minecraft:chests/abandoned_mineshaft"),
            [true, false, true, true, true]
        );
        let brushes = [false, false, false, true, false];
        assert_eq!(
            things("minecraft:chests/village/village_weaponsmith"),
            brushes
        );
        assert_eq!(things("minecraft:chests/spawn_bonus_chest"), brushes);
        assert_eq!(Chest::of("minecraft:chests/desert_pyramid"), None);
    }

    #[test]
    fn a_chest_has_a_thing_as_often_as_its_weight_says() {
        let percent = |chest: Chest, weight, ours| (chest.chance(weight, ours) * 100.0).round();
        assert_eq!(percent(Chest::Dungeon, 2, 2), 12.0);
        assert_eq!(percent(Chest::Mineshaft, 2, 2), 21.0);
        assert_eq!(percent(Chest::Blacksmith, 6, 6), 28.0);
        assert_eq!(percent(Chest::Bonus, 6, 6), 59.0);
        assert_eq!(percent(Chest::Dungeon, 2, 42), 9.0);
    }
}
