//! The hang glider's item in a hand. A click is never used up.

use mod_api::*;
use ox::glider::item::{Click, ITEM, click};

use super::entity::{is_out, put_away, take_out};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(ITEM);
    r.item_part(item, HangGlider);
}

struct HangGlider;

#[mod_api::horizon_part]
impl ItemPart for HangGlider {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            match click(is_out(host, player)) {
                Click::PutAway => put_away(host, event.player),
                Click::TakeOut => {
                    if take_out(host, player).is_none() {
                        log::warn!("no hang glider came out");
                    }
                }
            }
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}
