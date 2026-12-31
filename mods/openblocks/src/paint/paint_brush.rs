//! The paint brush (`ItemPaintBrush`): how it wears, and the ones in chests.

/// The last damage it still paints with.
pub const MOST_DAMAGE: u32 = 24;

/// The red, green and blue ones that lie in chests.
pub const LOOT: [u32; 3] = [0xFF_0000, 0x00_FF00, 0x00_00FF];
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
}
