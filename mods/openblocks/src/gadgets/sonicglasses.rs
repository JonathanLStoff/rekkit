//! The sonic glasses (`ItemSonicGlasses`) as dungeon loot. What they show is `sound_events`.

/// The original's `dungeonChest`.
pub const CHEST: &str = "minecraft:chests/simple_dungeon";
/// One entry of the chest: its weight. It is always one pair.
pub const WEIGHT: u32 = 2;

/// Whether the glasses are in the chest whose loot table is `table`.
pub fn is_loot(table: &str, enabled: bool) -> bool {
    enabled && table == CHEST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_in_the_dungeon_and_only_when_switched_on() {
        assert!(is_loot(CHEST, true));
        assert!(!is_loot(CHEST, false));
        assert!(!is_loot("minecraft:chests/abandoned_mineshaft", true));
    }
}
