//! The slimalyzer in a player's inventory. Its state is its kind (`base::kind`): 0 off, 1 on.

use mod_api::*;
use ox::gadgets::slimalyzer::{chunk, is_slime_chunk, signals};

use crate::base::kind;

const SLIMALYZER: &str = "openblocks:slimalyzer";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let slimalyzer = r.item_key(SLIMALYZER);
    r.item_part(slimalyzer, Slimalyzer);
}

struct Slimalyzer;

#[mod_api::horizon_part]
impl ItemPart for Slimalyzer {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        carried(host, event.slot, event.stack);
    }
}

fn carried(host: &mut dyn ServerHost, slot: i32, stack: &ItemStack) -> Option<()> {
    let level = host.level(host.dimension())?;
    let seed = level.seed(&*host)?;
    let player = host.acting_player()?.entity();
    let at = player.position(&*host)?;
    let player = player.uuid(host)?;
    let was = kind::of(stack);
    let on = is_slime_chunk(seed, chunk(at));
    if was == u32::from(on) {
        return None;
    }
    let place = ItemPlace::PlayerSlot { player, slot };
    let written = host.transaction(|host, tx| {
        let done = place.edit(host, tx, |stack| kind::set(stack, u32::from(on)));
        if done { Ok(()) } else { Err(()) }
    });
    if written.is_ok() && signals(was != 0, on) {
        const SIGNAL: &str = "openblocks:slimalyzer.signal";
        level.play_sound(host, SIGNAL, at, SoundSource::Players, 1.0, 1.0);
    }
    None
}
