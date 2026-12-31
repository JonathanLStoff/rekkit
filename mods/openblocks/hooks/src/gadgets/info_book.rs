//! The info book: a click with it opens its screen on the player's own client.

use mod_api::*;

pub const BOOK: &str = "openblocks:info_book";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let book = r.item_key(BOOK);
    r.item_part(book, Book);
}

struct Book;

#[mod_api::horizon_part]
impl ItemPart for Book {
    fn use_item(&self, host: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(_) = host {
            super::info_book_screen::open();
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}

pub fn stack(host: &dyn Host) -> Option<ItemStack> {
    let book = host.item_key(&Identifier::parse(BOOK).ok()?)?;
    Some(ItemStack::of(book))
}
