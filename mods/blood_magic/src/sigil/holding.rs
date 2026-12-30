pub const SLOTS: i32 = 5;

pub const START: i32 = SLOTS;

pub fn next(mode: i32) -> i32 {
    let index = mode + 1;
    if index >= SLOTS {
        0
    } else {
        index
    }
}

pub fn prev(mode: i32) -> i32 {
    let index = mode - 1;
    if index < 0 {
        SLOTS
    } else {
        index
    }
}

pub fn current(stored: Option<i32>) -> i32 {
    stored.unwrap_or(START).clamp(0, SLOTS)
}

pub const ITEM: &str = "blood_magic:sigil_of_holding";

pub const HELD: [&str; 20] = [
    "blood_magic:air_sigil",
    "blood_magic:sigil_of_the_blood_lamp",
    "blood_magic:divination_sigil",
    "blood_magic:fluid_sigil",
    "blood_magic:harvest_goddess_sigil",
    "blood_magic:lava_sigil",
    "blood_magic:sigil_of_elemental_affinity",
    "blood_magic:sigil_of_ender_severance",
    "blood_magic:sigil_of_the_green_grove",
    "blood_magic:sigil_of_haste",
    "blood_magic:sigil_of_magnetism",
    "blood_magic:sigil_of_supression",
    "blood_magic:sigil_of_the_assassin",
    "blood_magic:sigil_of_the_phantom_bridge",
    "blood_magic:sigil_of_the_fast_miner",
    "blood_magic:sigil_of_the_whirlwind",
    "blood_magic:sigil_of_compression",
    "blood_magic:sigil_of_sight",
    "blood_magic:void_sigil",
    "blood_magic:water_sigil",
];

pub fn may_hold(id: &str) -> bool {
    id != ITEM && HELD.contains(&id)
}
