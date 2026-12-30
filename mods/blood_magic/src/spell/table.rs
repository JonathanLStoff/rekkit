#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Simple {
    FireBurst,
    FrozenWater,
    WindGust,
    LightningBolt,
    HolyBlast,
    EarthBender,
    Explosions,
    Teleport,
    WateryGrave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ranged = 0,
    Melee = 1,
    Defensive = 2,
    Environmental = 3,
}

pub fn spell_for_item(id: &str) -> Option<Simple> {
    Some(match id {
        "minecraft:flint_and_steel" => Simple::FireBurst,
        "minecraft:ice" => Simple::FrozenWater,
        "minecraft:tnt" => Simple::Explosions,
        "blood_magic:apprentice_blood_orb" => Simple::HolyBlast,
        "minecraft:ghast_tear" => Simple::WindGust,
        "minecraft:glowstone_dust" => Simple::LightningBolt,
        "minecraft:water_bucket" => Simple::WateryGrave,
        "minecraft:obsidian" => Simple::EarthBender,
        "minecraft:ender_pearl" => Simple::Teleport,
        _ => return None,
    })
}

pub fn mode_for_skull(block: &str) -> Option<Mode> {
    Some(match block {
        "minecraft:skeleton_skull" | "minecraft:skeleton_wall_skull" => Mode::Ranged,
        "minecraft:wither_skeleton_skull" | "minecraft:wither_skeleton_wall_skull" => Mode::Melee,
        "minecraft:zombie_head" | "minecraft:zombie_wall_head" => Mode::Defensive,
        "minecraft:creeper_head" | "minecraft:creeper_wall_head" => Mode::Environmental,
        _ => return None,
    })
}

pub fn energy(spell: Simple, mode: Mode) -> u32 {
    let row = match spell {
        Simple::FireBurst => [100, 300, 400, 100],
        Simple::FrozenWater => [100, 200, 150, 100],
        Simple::WindGust => [300, 400, 300, 500],
        Simple::LightningBolt => [75, 200, 700, 700],
        Simple::HolyBlast => [100, 300, 500, 400],
        Simple::EarthBender => [100, 150, 350, 200],
        Simple::Explosions => [400, 500, 1900, 1500],
        Simple::Teleport => [500, 300, 500, 1000],
        Simple::WateryGrave => [250, 350, 500, 750],
    };
    row[mode as usize]
}
