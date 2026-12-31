//! Satchels and florbs: the rules without the engine.

/// The millibuckets of fluid one florb holds.
pub const FLORB_MB: u32 = 1000;
pub const FLORB: &str = "thermal_rustpansion:florb";
pub const FLORB_MAGMATIC: &str = "thermal_rustpansion:florb_magmatic";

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
    ("thermal_rustpansion:satchel_creative", Tier::Creative),
    ("thermal_rustpansion:satchel_basic", Tier::Basic),
    ("thermal_rustpansion:satchel_hardened", Tier::Hardened),
    ("thermal_rustpansion:satchel_reinforced", Tier::Reinforced),
    ("thermal_rustpansion:satchel_resonant", Tier::Resonant),
];

/// The tier of a satchel item; None for any other item.
pub fn tier_of(item: &str) -> Option<Tier> {
    TIERS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, tier)| *tier)
}

/// CoFHProps.STORAGE_SIZE (CoFHCore 3.1.4, read with javap). A satchel's index is its meta plus its
/// holding level, capped at the last entry; creative (meta 0) always takes index 0.
const STORAGE_SIZE: [usize; 13] = [1, 9, 18, 27, 36, 45, 54, 63, 72, 80, 88, 96, 104];

/// Every slot count a satchel can reach: one menu each (`horizon/menu/satchel_N.json`).
pub const MENU_SIZES: [usize; 9] = [1, 9, 18, 27, 36, 45, 54, 63, 72];

impl Tier {
    /// Slots of this tier with `holding` levels of the holding enchantment (EnchantmentHolding, max 4).
    pub fn slots(self, holding: i32) -> usize {
        let meta = self as i32;
        let index = if meta == 0 {
            0
        } else {
            (meta + holding).clamp(0, 12)
        };
        STORAGE_SIZE[index as usize]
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

/// (fluid, temperature, viscosity): `TFFluids#preInit`; water and lava are Forge's. The engine exposes neither.
pub const FLUIDS: [(&str, i32, i32); 12] = [
    ("minecraft:water", 300, 1000),
    ("minecraft:lava", 1300, 6000),
    ("thermal_rustpansion:redstone", 300, 1500),
    ("thermal_rustpansion:glowstone", 300, 100),
    ("thermal_rustpansion:ender", 300, 3000),
    ("thermal_rustpansion:pyrotheum", 4000, 1200),
    ("thermal_rustpansion:cryotheum", 50, 3000),
    ("thermal_rustpansion:aerotheum", 300, 100),
    ("thermal_rustpansion:petrotheum", 400, 1500),
    ("thermal_rustpansion:mana", 350, 6000),
    ("thermal_rustpansion:steam", 750, 200),
    ("thermal_rustpansion:coal", 300, 2000),
];

/// Another mod's fluid counts as water.
fn fluid_row(fluid: &str) -> (i32, i32) {
    FLUIDS
        .iter()
        .find(|(id, ..)| *id == fluid)
        .map_or((300, 1000), |&(_, heat, thick)| (heat, thick))
}

pub fn temperature_of(fluid: &str) -> i32 {
    fluid_row(fluid).0
}

pub fn viscosity_of(fluid: &str) -> i32 {
    fluid_row(fluid).1
}
