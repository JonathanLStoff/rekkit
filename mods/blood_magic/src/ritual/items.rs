use super::RuneKind;

pub const TOOLS: [(&str, RuneKind); 6] = [
    (
        "blood_magic:elemental_inscription_tool_water",
        RuneKind::Water,
    ),
    (
        "blood_magic:elemental_inscription_tool_fire",
        RuneKind::Fire,
    ),
    (
        "blood_magic:elemental_inscription_tool_earth",
        RuneKind::Earth,
    ),
    ("blood_magic:elemental_inscription_tool_air", RuneKind::Air),
    (
        "blood_magic:elemental_inscription_tool_dusk",
        RuneKind::Dusk,
    ),
    (
        "blood_magic:elemental_inscription_tool_dawn",
        RuneKind::Dawn,
    ),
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
