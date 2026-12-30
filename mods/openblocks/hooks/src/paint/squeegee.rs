//! The squeegee in a player's hand.

use mod_api::*;
use ox::paint::squeegee::SOUND;
use rekkit_hooks::game::Game;

use super::canvas;

pub const SQUEEGEE: &str = "openblocks:squeegee";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let squeegee = r.item_key(SQUEEGEE);
    r.item_part(squeegee, Squeegee);
}

struct Squeegee;

#[mod_api::horizon_part]
impl ItemPart for Squeegee {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let side = canvas::side_of(event.face)?;
        let sneaks = game.is_sneaking();
        if !canvas::clean(&mut game, event.pos, side, sneaks) {
            return None;
        }
        super::heard(&mut game, SOUND, 1.0, 1.0);
        Some(InteractionResult::Success)
    }
}
