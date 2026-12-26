//! Satchels and florbs: the rules without the engine.

/// The millibuckets of fluid one florb holds.
pub const FLORB_MB: u32 = 1000;
pub const FLORB: &str = "thermal_expansion:florb";
pub const FLORB_MAGMATIC: &str = "thermal_expansion:florb_magmatic";

/// A satchel's tier, by its item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Creative,
    Basic,
    Hardened,
    Reinforced,
    Resonant,
}

const TIERS: [(&str, Tier); 5] = [
    ("thermal_expansion:satchel_creative", Tier::Creative),
    ("thermal_expansion:satchel_basic", Tier::Basic),
    ("thermal_expansion:satchel_hardened", Tier::Hardened),
    ("thermal_expansion:satchel_reinforced", Tier::Reinforced),
    ("thermal_expansion:satchel_resonant", Tier::Resonant),
];

/// The tier of a satchel item; None for any other item.
pub fn tier_of(item: &str) -> Option<Tier> {
    TIERS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, tier)| *tier)
}

impl Tier {
    /// Slots of each tier.
    /// shortcut: counts from memory, CoFHProps.STORAGE_SIZE not read; no holding enchantment. Upgrade when the table is read.
    pub fn slots(self) -> usize {
        match self {
            Tier::Creative | Tier::Resonant => 54,
            Tier::Basic => 27,
            Tier::Hardened => 36,
            Tier::Reinforced => 45,
        }
    }
}

/// A satchel never goes into a satchel.
pub fn accepts(item: &str) -> bool {
    tier_of(item).is_none()
}

pub fn is_florb(item: &str) -> bool {
    item == FLORB || item == FLORB_MAGMATIC
}

/// The florb a fluid of this temperature fills: magmatic from 1000 up.
pub fn florb_of(temperature: i32) -> &'static str {
    if temperature >= 1000 {
        FLORB_MAGMATIC
    } else {
        FLORB
    }
}

/// shortcut: temperatures from memory (vanilla lava and water, pyrotheum), the engine exposes none. Upgrade when it does.
pub fn temperature_of(fluid: &str) -> i32 {
    match fluid {
        "minecraft:lava" => 1300,
        "thermal_expansion:pyrotheum" => 1000,
        _ => 300,
    }
}
