//! The technicolor glasses in chests (`Config.java` 683 to 687). What every pair shows is `rule`.

/// The original's `dungeonChest` and `mineshaftCorridor`.
pub const CHESTS: [&str; 2] = [
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/abandoned_mineshaft",
];
/// One entry of each chest: its weight. It is always one pair.
pub const WEIGHT: u32 = 2;

/// Whether the glasses are in the chest whose loot table is `table`.
pub fn is_loot(table: &str, enabled: bool) -> bool {
    enabled && CHESTS.contains(&table)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_two_chests_and_only_when_switched_on() {
        for chest in CHESTS {
            assert!(is_loot(chest, true));
            assert!(!is_loot(chest, false));
        }
        assert!(!is_loot("minecraft:chests/buried_treasure", true));
    }
}
