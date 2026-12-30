use crate::reagent::Reagent;

pub const JAR_REAGENT_NEEDED: u32 = 32_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Fire,
    Water,
    Earth,
    Wind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Helmet,
    Plate,
    Leggings,
    Boots,
}

impl Piece {
    pub const ALL: [Piece; 4] = [Piece::Helmet, Piece::Plate, Piece::Leggings, Piece::Boots];
}

impl Element {
    pub const ALL: [Element; 4] = [Element::Fire, Element::Water, Element::Earth, Element::Wind];

    pub fn reagent(self) -> Reagent {
        match self {
            Element::Fire => Reagent::Incendium,
            Element::Water => Reagent::Aquasalus,
            Element::Earth => Reagent::Terrae,
            Element::Wind => Reagent::Aether,
        }
    }

    pub fn omega_id(self, piece: Piece) -> &'static str {
        OMEGA_IDS[self as usize][piece as usize]
    }

    pub fn bound_id(self, piece: Piece) -> &'static str {
        BOUND_IDS[self as usize][piece as usize]
    }

    pub fn cost_per_tick(self, halved: bool) -> f32 {
        match self {
            Element::Earth => 1.0,
            _ if halved => 0.5,
            _ => 1.0,
        }
    }

    pub fn piece_modifiers(
        self,
        piece: Piece,
        y: i32,
        biome: Option<Biome>,
    ) -> Vec<(Attribute, f64)> {
        let boost = armour_boost(piece);
        match self {
            Element::Earth => vec![
                (Attribute::Health, boost * 0.05 * height_factor(y)),
                (Attribute::Damage, boost * 0.03 * height_factor(y)),
                (Attribute::Knockback, 0.25),
            ],
            Element::Wind => {
                let level = wind_level(y);
                vec![
                    (Attribute::Health, boost * 0.05 * level),
                    (Attribute::Damage, boost * 0.02 * level),
                ]
            }
            Element::Fire | Element::Water => match biome {
                Some(biome) => {
                    let factor = biome.factor(self);
                    vec![
                        (Attribute::Health, boost * 0.05 * factor),
                        (Attribute::Damage, boost * 0.03 * factor),
                    ]
                }
                None => Vec::new(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Biome {
    nether: bool,
    ocean: bool,
    frozen_ocean: bool,
    hot: bool,
    snowy: bool,
}

impl Biome {
    pub fn of(id: &str, temperature: f64) -> Biome {
        Biome {
            nether: matches!(
                id,
                "minecraft:nether_wastes"
                    | "minecraft:crimson_forest"
                    | "minecraft:warped_forest"
                    | "minecraft:soul_sand_valley"
                    | "minecraft:basalt_deltas"
            ),
            ocean: matches!(id, "minecraft:ocean" | "minecraft:deep_ocean"),
            frozen_ocean: matches!(id, "minecraft:frozen_ocean" | "minecraft:deep_frozen_ocean"),
            hot: temperature >= 1.0,
            snowy: temperature < 0.15,
        }
    }

    fn factor(self, element: Element) -> f64 {
        match element {
            Element::Water if self.nether => -0.5,
            Element::Water if self.ocean || self.frozen_ocean => 2.0,
            Element::Water if self.snowy => 1.5,
            Element::Fire if self.nether => 2.0,
            Element::Fire if self.ocean => -0.5,
            Element::Fire if self.hot => 1.5,
            _ => 0.5,
        }
    }
}

fn wind_level(y: i32) -> f64 {
    f64::from(y.min(255)) / 64.0 * 1.5 - 1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Health,
    Damage,
    Knockback,
}

impl Attribute {
    pub const ALL: [Attribute; 3] = [Attribute::Health, Attribute::Damage, Attribute::Knockback];
}

pub fn armour_boost(piece: Piece) -> f64 {
    match piece {
        Piece::Helmet => 2.5,
        Piece::Plate => 4.0,
        Piece::Leggings => 3.5,
        Piece::Boots => 2.0,
    }
}

fn height_factor(y: i32) -> f64 {
    if y <= 50 {
        1.5
    } else if y >= 100 {
        -0.5
    } else {
        0.5
    }
}

pub fn duration_ticks(stability: i32) -> u32 {
    (18_000.0 + 18_000.0 * f64::from(stability.max(0) / 700).sqrt()) as u32
}

const OMEGA_IDS: [[&str; 4]; 4] = [
    [
        "blood_magic:fire_omega_helmet",
        "blood_magic:fire_omega_plate",
        "blood_magic:fire_omega_leggings",
        "blood_magic:fire_omega_boots",
    ],
    [
        "blood_magic:water_omega_helmet",
        "blood_magic:water_omega_plate",
        "blood_magic:water_omega_leggings",
        "blood_magic:water_omega_boots",
    ],
    [
        "blood_magic:earth_omega_helmet",
        "blood_magic:earth_omega_plate",
        "blood_magic:earth_omega_leggings",
        "blood_magic:earth_omega_boots",
    ],
    [
        "blood_magic:wind_omega_helmet",
        "blood_magic:wind_omega_plate",
        "blood_magic:wind_omega_leggings",
        "blood_magic:wind_omega_boots",
    ],
];

const BOUND_IDS: [[&str; 4]; 4] = [
    [
        "blood_magic:bound_helmet",
        "blood_magic:bound_plate",
        "blood_magic:bound_leggings",
        "blood_magic:bound_boots",
    ],
    [
        "blood_magic:bound_helmet",
        "blood_magic:bound_plate",
        "blood_magic:bound_leggings",
        "blood_magic:bound_boots",
    ],
    [
        "blood_magic:bound_helmet",
        "blood_magic:bound_plate",
        "blood_magic:bound_leggings",
        "blood_magic:bound_boots",
    ],
    [
        "blood_magic:bound_helmet",
        "blood_magic:bound_plate",
        "blood_magic:bound_leggings",
        "blood_magic:bound_boots",
    ],
];
