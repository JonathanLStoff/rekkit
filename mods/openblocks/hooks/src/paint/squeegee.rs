//! The squeegee in a player's hand.

use mod_api::*;
use ox::paint::canvas::is_canvas;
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
        let host = match host {
            HostSide::Server(host) => host,
            // Else the off hand would act as well.
            HostSide::Client(host) => {
                let level = host.client_session().client_level()?;
                let block = level.block(&*host, event.pos)?.id(&*host);
                return is_canvas(&block).then_some(InteractionResult::Success);
            }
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
