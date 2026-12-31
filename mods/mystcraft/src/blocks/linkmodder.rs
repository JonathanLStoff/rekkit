pub const HARDNESS: f32 = 2.0;
pub const RESISTANCE: f32 = 2.0;
pub const BOOK_SLOT: usize = 0;
pub const LINK_BOOK: &str = "mystcraft:linkbook";

pub fn accepts(slot: usize, item_id: &str) -> bool {
    slot == BOOK_SLOT && item_id == LINK_BOOK
}
