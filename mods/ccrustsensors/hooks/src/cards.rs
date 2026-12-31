use mod_api::*;
use rekkit_hooks::Game;
use sensors::cards::{CARDS, Clicked, Kind, MAGIC, Outcome, click};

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

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let held = event.click.stack.and_then(sensor::card_of);
    let magic = held.is_some_and(|card| card.kind == Kind::Sensor(MAGIC));
    if click(held, Clicked::Other) == Outcome::Nothing
        && (!magic || has_block_entity(host, event.click.pos))
    {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Success;
    }
}

fn has_block_entity(host: HostSide, pos: [i32; 3]) -> bool {
    match host {
        HostSide::Client(host) => host
            .client_session()
            .client_level()
            .is_some_and(|level| host.block_entity(level, pos).is_some()),
        HostSide::Server(host) => {
            Game::new(host).is_some_and(|game| game.host.block_entity(game.level, pos).is_some())
        }
    }
}

struct TransmitterCard;

#[mod_api::horizon_part]
impl ItemPart for TransmitterCard {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((Text::literal("Mode:Public"), GREY));
    }
}
