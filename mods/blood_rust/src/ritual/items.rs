use super::RuneKind;

pub const TOOLS: [(&str, RuneKind); 6] = [
    (
        "blood_rust:elemental_inscription_tool_water",
        RuneKind::Water,
    ),
    ("blood_rust:elemental_inscription_tool_fire", RuneKind::Fire),
    (
<<<<<<< HEAD
=======
        "blood_rust:elemental_inscription_tool_fire",
        RuneKind::Fire,
    ),
    (
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        "blood_rust:elemental_inscription_tool_earth",
        RuneKind::Earth,
    ),
    ("blood_rust:elemental_inscription_tool_air", RuneKind::Air),
<<<<<<< HEAD
    ("blood_rust:elemental_inscription_tool_dusk", RuneKind::Dusk),
    ("blood_rust:elemental_inscription_tool_dawn", RuneKind::Dawn),
=======
    (
        "blood_rust:elemental_inscription_tool_dusk",
        RuneKind::Dusk,
    ),
    (
        "blood_rust:elemental_inscription_tool_dawn",
        RuneKind::Dawn,
    ),
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
];

pub fn rune_of(item: &str) -> Option<RuneKind> {
    TOOLS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, kind)| *kind)
}

pub fn worn_out(damage: u32, max: u32) -> bool {
    max != 0 && damage >= max
}

pub fn after_write(damage: u32) -> u32 {
    damage + 1
}

pub fn after_air(damage: u32) -> u32 {
    damage.saturating_sub(1)
}
