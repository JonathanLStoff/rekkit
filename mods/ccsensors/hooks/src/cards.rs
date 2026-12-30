//! The cards in hand: the sensor cards' swallowed click and the transmitter cards' tooltip.

use mod_api::*;
use sensors::cards::{CARDS, Clicked, Kind, Outcome, click};

use crate::sensor;

const GREY: u32 = 0xFFAA_AAAA;

pub fn register(r: &mut dyn Registrar, _: &RegistrationContext) {
    for card in &CARDS {
        if let Kind::Transmitter(_) = card.kind {
            let key = r.item_key(card.id);
            r.item_part(key, TransmitterCard);
        }
    }
}

/// A sensor card that does nothing uses the click up before any block hears of it, a chest or a
/// door included. Told on both sides, so the client shows no opening door either.
pub fn right_click_block(event: &mut RightClickBlockEvent<'_>) {
    let held = event.click.stack.and_then(sensor::card_of);
    if held.is_some() && click(held, Clicked::Other) == Outcome::Nothing {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Success;
    }
}

struct TransmitterCard;

#[mod_api::horizon_part]
impl ItemPart for TransmitterCard {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((Text::literal("Mode:Public"), GREY));
    }
}
