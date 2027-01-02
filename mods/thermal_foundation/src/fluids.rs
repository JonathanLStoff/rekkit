#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fluid {
    Redstone,
    Glowstone,
    Ender,
    Pyrotheum,
    Cryotheum,
    Aerotheum,
    Petrotheum,
    Mana,
    Steam,
    Coal,
}

pub const ALL: [Fluid; 10] = [
    Fluid::Redstone,
    Fluid::Glowstone,
    Fluid::Ender,
    Fluid::Pyrotheum,
    Fluid::Cryotheum,
    Fluid::Aerotheum,
    Fluid::Petrotheum,
    Fluid::Mana,
    Fluid::Steam,
    Fluid::Coal,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Potion {
    pub id: &'static str,
    pub level: u8,
    pub ticks: i32,
}

pub const ENDER_CONTACT_RANGE: i32 = 8;
pub const ENDER_CONTACT_HEIGHT: i32 = 8;
pub const ENDER_CONTACT_TICKS: i32 = 8;
pub const MANA_CONTACT_RANGE: i32 = 8;
pub const MANA_CONTACT_HEIGHT: i32 = 8;
pub const MANA_CONTACT_TICKS: i32 = 4;
pub const MANA_CONTACT_ODDS: u32 = 100;
pub const MANA_FIRE_OR_SNOW_ODDS: u32 = 2;
pub const INTERACTION_SOUND_ODDS: u32 = 16;
pub const FLOAT_ODDS: u32 = 3;
pub const PYROTHEUM_FIRE_SPREAD: u32 = 800;
pub const CREEPER_BLAST_RADIUS: f32 = 6.0;
pub const CONTACT_TICKS: i32 = 8;

const GLOWSTONE_CONTACT: &[Potion] = &[
    Potion {
        id: "minecraft:speed",
        level: 1,
        ticks: 120,
    },
    Potion {
        id: "minecraft:jump_boost",
        level: 1,
        ticks: 120,
    },
];
const AEROTHEUM_CONTACT: &[Potion] = &[
    Potion {
        id: "minecraft:invisibility",
        level: 1,
        ticks: 60,
    },
    Potion {
        id: "minecraft:water_breathing",
        level: 1,
        ticks: 600,
    },
];
const PETROTHEUM_CONTACT: &[Potion] = &[
    Potion {
        id: "minecraft:haste",
        level: 3,
        ticks: 600,
    },
    Potion {
        id: "minecraft:night_vision",
        level: 1,
        ticks: 600,
    },
    Potion {
        id: "minecraft:resistance",
        level: 2,
        ticks: 600,
    },
];
const CRYOTHEUM_GOLEM_CONTACT: &[Potion] = &[
    Potion {
        id: "minecraft:speed",
        level: 1,
        ticks: 120,
    },
    Potion {
        id: "minecraft:regeneration",
        level: 1,
        ticks: 120,
    },
];
const NO_POTIONS: &[Potion] = &[];

impl Fluid {
    pub const fn name(self) -> &'static str {
        match self {
            Fluid::Redstone => "redstone",
            Fluid::Glowstone => "glowstone",
            Fluid::Ender => "ender",
            Fluid::Pyrotheum => "pyrotheum",
            Fluid::Cryotheum => "cryotheum",
            Fluid::Aerotheum => "aerotheum",
            Fluid::Petrotheum => "petrotheum",
            Fluid::Mana => "mana",
            Fluid::Steam => "steam",
            Fluid::Coal => "coal",
        }
    }

    pub const fn light(self) -> u8 {
        match self {
            Fluid::Redstone => 7,
            Fluid::Glowstone | Fluid::Pyrotheum | Fluid::Mana => 15,
            Fluid::Ender => 3,
            _ => 0,
        }
    }

    pub const fn levels(self) -> u8 {
        match self {
            Fluid::Redstone | Fluid::Steam => 8,
            Fluid::Glowstone | Fluid::Aerotheum | Fluid::Petrotheum | Fluid::Mana | Fluid::Coal => {
                6
            }
            Fluid::Pyrotheum | Fluid::Cryotheum => 5,
            Fluid::Ender => 4,
        }
    }

    pub const fn drop_off(self) -> i32 {
        let levels = self.levels() as i32;
        (8 + levels - 1) / levels
    }

    pub const fn rises(self) -> bool {
        matches!(self, Fluid::Glowstone | Fluid::Aerotheum | Fluid::Steam)
    }

    pub const fn contact_ticks(self) -> Option<i32> {
        match self {
            Fluid::Glowstone | Fluid::Aerotheum | Fluid::Petrotheum | Fluid::Cryotheum => {
                Some(CONTACT_TICKS)
            }
            Fluid::Ender => Some(ENDER_CONTACT_TICKS),
            Fluid::Mana => Some(MANA_CONTACT_TICKS),
            _ => None,
        }
    }

    pub const fn creeper_blast(self) -> Option<f32> {
        match self {
            Fluid::Pyrotheum => Some(CREEPER_BLAST_RADIUS),
            _ => None,
        }
    }
}

pub fn contact_potions(fluid: Fluid, kind: &str) -> &'static [Potion] {
    match fluid {
        Fluid::Glowstone => GLOWSTONE_CONTACT,
        Fluid::Aerotheum => AEROTHEUM_CONTACT,
        Fluid::Petrotheum => PETROTHEUM_CONTACT,
        Fluid::Cryotheum if matches!(kind, "minecraft:snow_golem" | "thermal_foundation:blizz") => {
            CRYOTHEUM_GOLEM_CONTACT
        }
        _ => NO_POTIONS,
    }
}

pub fn cryotheum_damage(kind: &str) -> Option<f32> {
    match kind {
        "minecraft:blaze" => Some(10.0),
        "minecraft:zombie"
        | "minecraft:creeper"
        | "minecraft:snow_golem"
        | "thermal_foundation:blizz" => None,
        _ => Some(2.0),
    }
}

pub fn convert(fluid: Fluid, neighbour: &str) -> Option<&'static str> {
    match (fluid, neighbour) {
        (Fluid::Pyrotheum, "minecraft:cobblestone")
        | (Fluid::Pyrotheum, "minecraft:water")
        | (Fluid::Pyrotheum, "minecraft:flowing_water")
        | (Fluid::Pyrotheum, "minecraft:ice") => Some("minecraft:stone"),
        (Fluid::Pyrotheum, "minecraft:grass_block")
        | (Fluid::Cryotheum, "minecraft:grass_block") => Some("minecraft:dirt"),
        (Fluid::Pyrotheum, "minecraft:sand") => Some("minecraft:glass"),
        (Fluid::Cryotheum, "minecraft:vine") | (Fluid::Cryotheum, "minecraft:tall_grass") => {
            Some("minecraft:air")
        }
        (Fluid::Pyrotheum, "minecraft:packed_ice")
        | (Fluid::Pyrotheum, "minecraft:snow")
        | (Fluid::Cryotheum, "minecraft:fire") => Some("minecraft:air"),
        (Fluid::Cryotheum, "minecraft:water") => Some("minecraft:ice"),
        (Fluid::Cryotheum, "minecraft:flowing_water") => Some("minecraft:packed_ice"),
        (Fluid::Cryotheum, "minecraft:lava") => Some("minecraft:obsidian"),
        (Fluid::Cryotheum, "minecraft:flowing_lava") => Some("minecraft:stone"),
        (Fluid::Petrotheum, "minecraft:stone")
        | (Fluid::Petrotheum, "minecraft:cobblestone")
        | (Fluid::Petrotheum, "minecraft:stone_bricks")
        | (Fluid::Petrotheum, "minecraft:mossy_cobblestone") => Some("minecraft:gravel"),
        (Fluid::Mana, "minecraft:dirt") => Some("minecraft:grass_block"),
        (Fluid::Mana, "minecraft:glass") => Some("minecraft:sand"),
        _ => None,
    }
}

pub fn motion_in(fluid: Fluid, motion: [f64; 3]) -> Option<[f64; 3]> {
    let mut out = motion;
    match fluid {
        Fluid::Cryotheum => {
            for v in &mut out {
                if v.abs() > 0.05 {
                    *v *= 0.05;
                }
            }
        }
        Fluid::Aerotheum => {
            let horizontal = (out[0] * out[0] + out[2] * out[2]).sqrt();
            if horizontal > 0.1 {
                let scale = 0.1 / horizontal;
                out[0] *= scale;
                out[2] *= scale;
            }
            if out[1] < -0.2 {
                out[1] *= 0.5;
            }
        }
        Fluid::Glowstone if out[1] < -0.2 => out[1] *= 0.5,
        _ => {}
    }
    (out != motion).then_some(out)
}

pub fn redstone_power(fluid: Fluid, level: i32) -> i32 {
    match fluid {
        Fluid::Redstone => (2 * level + 1).min(15),
        Fluid::Mana => 15,
        _ => 0,
    }
}

pub fn teleport_offset(rolls: [i32; 3]) -> [i32; 3] {
    [
        rolls[0] - ENDER_CONTACT_RANGE,
        rolls[1],
        rolls[2] - ENDER_CONTACT_RANGE,
    ]
}
