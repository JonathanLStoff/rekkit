use crate::machines::id_of;
use ex::block_entities::displays::{self, Kind};
use mod_api::*;
use rekkit_hooks::game::Game;

pub const BOOKSTAND: &str = "mystcraft:bookstand";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BOOKSTAND);
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: None,
            inputs: vec![0],
            outputs: vec![0],
            faces: std::array::from_fn(|_| vec![0]),
        },
    );
}

pub fn in_slot(game: &Game, pos: [i32; 3]) -> bool {
    matches!(
        displays::kind(&game.native_block(pos)),
        Some(Kind::Bookstand)
    )
}

pub fn slot_book(game: &Game, pos: [i32; 3]) -> Option<ItemStack> {
    if !in_slot(game, pos) {
        return None;
    }
    game.item_slots(pos).into_iter().next().flatten()
}

pub fn admits(slot: u32, item: ItemKey) -> bool {
    slot == 0 && id_of(item).is_some_and(|id| Kind::Bookstand.accepts(id))
}
