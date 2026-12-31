//! Gives each player the info book at their first join.

use mod_api::*;
use ox::base::config::settings;
use ox::gadgets::info_book_join::{SAVED, gives};

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn player_logged_in(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    let settings = settings();
    if !settings.switches.has(super::info_book::BOOK) {
        return None;
    }
    let player = host.player(player)?;
    let [kept, ours, flag] = SAVED;
    let mut data = player.persistent_data(&*host)?;
    let mut outer = inner(&data, kept);
    let mut own = inner(&outer, ours);
    let had = matches!(own.get(&flag.into()), Some(&Tag::Byte(had)) if had != 0);
    if !gives(settings.features.info_book, had) {
        return None;
    }
    let book = super::info_book::stack(&*host)?;
    own.insert(flag.into(), Tag::Byte(1));
    outer.insert(ours.into(), Tag::Compound(own));
    data.insert(kept.into(), Tag::Compound(outer));
    // The flag first: a book that cannot be noted down would come again at every join.
    if let Err(error) = player.set_persistent_data(host, data) {
        log::error!("no info book, the player's file refused its flag: {error:?}");
        return None;
    }
    // What does not fit falls at the player's feet.
    if let Err(error) = player.give_stack(host, book) {
        log::error!("no info book: {error:?}");
    }
    None
}

fn inner(data: &Compound, name: &str) -> Compound {
    match data.get(&name.into()) {
        Some(Tag::Compound(inner)) => inner.clone(),
        _ => Compound::default(),
    }
}
