use std::ops::Range;

pub const INPUT_SLOT: usize = 0;
pub const PAPER_SLOT: usize = 1;
pub const INK_SLOT: usize = 2;
pub const EMPTY_SLOT: usize = 3;
pub const TAB_SLOTS: Range<usize> = 4..8;
pub const NOTEBOOK_COUNT: usize = 25;
pub const INK: &str = "mystcraft:liquid";
pub const INK_CAPACITY: u32 = 1000;
pub const INK_PER_SYMBOL: u32 = 50;
pub const PAGE: &str = "mystcraft:page";
pub const NOTEBOOK: &str = "mystcraft:notebook";
pub const LINK_BOOK: &str = "mystcraft:linkbook";
pub const PAPER: &str = "minecraft:paper";
pub const VIAL: &str = "mystcraft:vial";
pub const LIQUID: &str = "mystcraft:liquid";
pub const GLASS_BOTTLE: &str = "minecraft:glass_bottle";
pub const VIAL_INK: u32 = 1000;

pub fn accepts(slot: usize, item_id: &str) -> bool {
    use super::page_binder::AGE_BOOK;
    match slot {
        INPUT_SLOT => matches!(item_id, PAGE | NOTEBOOK | AGE_BOOK | LINK_BOOK),
        PAPER_SLOT => item_id == PAPER,
        INK_SLOT => matches!(item_id, VIAL | LIQUID),
        EMPTY_SLOT => false,
        _ => TAB_SLOTS.contains(&slot) && matches!(item_id, NOTEBOOK | AGE_BOOK),
    }
}

pub fn pour(have: u32) -> Option<u32> {
    let next = have.checked_add(VIAL_INK)?;
    (next <= INK_CAPACITY).then_some(next)
}

pub fn pay(have: u32) -> Option<u32> {
    have.checked_sub(INK_PER_SYMBOL)
}
