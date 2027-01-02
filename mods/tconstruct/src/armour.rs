use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmourSlot {
    Head,
    Chest,
    Legs,
    Boots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TravelPiece {
    pub id: &'static str,
    pub slot: ArmourSlot,
    pub base_defence: u32,
    pub max_defence: u32,
    pub durability: u32,
}

pub const TRAVEL: &[TravelPiece] = &[
    TravelPiece {
        id: "travel_helmet",
        slot: ArmourSlot::Head,
        base_defence: 0,
        max_defence: 4,
        durability: 1035,
    },
    TravelPiece {
        id: "travel_chestplate",
        slot: ArmourSlot::Chest,
        base_defence: 4,
        max_defence: 10,
        durability: 1035,
    },
    TravelPiece {
        id: "travel_wings",
        slot: ArmourSlot::Chest,
        base_defence: 4,
        max_defence: 10,
        durability: 1035,
    },
    TravelPiece {
        id: "travel_leggings",
        slot: ArmourSlot::Legs,
        base_defence: 2,
        max_defence: 8,
        durability: 1035,
    },
    TravelPiece {
        id: "travel_boots",
        slot: ArmourSlot::Boots,
        base_defence: 2,
        max_defence: 6,
        durability: 1035,
    },
];

pub const TRAVEL_STEP: f64 = 1.0;
pub const VANILLA_STEP: f64 = 0.6;
pub const VEST_WATER_FACTOR: f64 = 1.2;
pub const VEST_WATER_CAP: f64 = 0.2;
pub const WINGS_JUMP_BOOST: f64 = 0.2;
pub const WINGS_SNEAK_FALL: f64 = -0.8;
pub const GLOVE_SPEED_DIVISOR: f32 = 250.0;
pub const GLOVE_SPEED_BOOST: f32 = 1000.0;

pub fn piece(id: &str) -> Option<&'static TravelPiece> {
    TRAVEL.iter().find(|p| p.id == id)
}

pub fn slimy_fall(distance: f64, level: u32) -> f64 {
    distance / f64::from(1 + level)
}

pub fn mined_speed(speed: f32, value: f32) -> f32 {
    (speed + value / GLOVE_SPEED_DIVISOR) * (1.0 + value / GLOVE_SPEED_BOOST)
}

pub fn swim_velocity(motion: [f64; 3]) -> [f64; 3] {
    motion.map(|axis| (axis * VEST_WATER_FACTOR).clamp(-VEST_WATER_CAP, VEST_WATER_CAP))
}

pub fn wings_jump_velocity(rise: f64) -> f64 {
    rise + WINGS_JUMP_BOOST
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArmourPiece {
    pub slot: ArmourSlot,
    pub damage: u32,
    pub total_durability: u32,
    pub base_defence: u32,
    pub max_defence: u32,
    pub damage_reduction: u32,
    pub modifier_slots: u8,
    pub modifiers: Vec<(String, u32)>,
    pub broken: bool,
}
