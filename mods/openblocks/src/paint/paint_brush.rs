//! The paint brush (`ItemPaintBrush`): how it wears, and the chests one may lie in.

/// The last damage it still paints with.
pub const MOST_DAMAGE: u32 = 24;

/// The original's red, green and blue ones.
pub const LOOT: [u32; 3] = [0xFF_0000, 0x00_FF00, 0x00_00FF];
/// The weight of each in a chest, where one or two lie.
pub const WEIGHT: u32 = 1;

/// The original's `dungeonChest`, `villageBlacksmith`, `bonusChest` and `mineshaftCorridor`.
const CHESTS: [&str; 4] = [
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/village/village_weaponsmith",
    "minecraft:chests/spawn_bonus_chest",
    "minecraft:chests/abandoned_mineshaft",
];

/// Whether brushes are in the chest whose loot table is `table`.
pub fn is_loot(table: &str, enabled: bool) -> bool {
    enabled && CHESTS.contains(&table)
}

/// Its damage after another use; None once the paint is used up: it is a plain brush again.
pub fn worn(damage: u32) -> Option<u32> {
    (damage < MOST_DAMAGE).then_some(damage + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paint_lasts_for_25_uses() {
        let mut uses = 1;
        let mut damage = 0;
        while let Some(next) = worn(damage) {
            damage = next;
            uses += 1;
        }
        assert_eq!((damage, uses), (24, 25));
    }

    #[test]
    fn brushes_lie_in_four_kinds_of_chest() {
        assert!(is_loot("minecraft:chests/spawn_bonus_chest", true));
        assert!(!is_loot("minecraft:chests/spawn_bonus_chest", false));
        assert!(!is_loot("minecraft:chests/desert_pyramid", true));
    }
}
