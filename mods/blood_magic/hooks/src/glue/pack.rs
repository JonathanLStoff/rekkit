use std::collections::HashMap;

use blood_magic::omega::bloodpack;
use mod_api::*;
use rekkit_hooks::{Game, bridge};

use super::{altar, bound, network};

const PACK: &str = "blood_magic:blood_letters_pack";

const STORED: &str = "storedLP";

struct Pack;

#[mod_api::horizon_part]
impl ItemPart for Pack {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let stored = stored_lp(event.stack);
        if stored <= 0 {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let moved = altar::fill_main(&mut game, event.pos, stored)?;
        let mut stack = event.stack.clone();
        set_stored(&mut stack, stored - moved);
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }
}

fn stored_lp(stack: &ItemStack) -> i32 {
    bridge::custom_data(stack)
        .get(STORED)
        .and_then(|lp| lp.parse().ok())
        .unwrap_or(0)
}

fn set_stored(stack: &mut ItemStack, lp: i32) {
    let mut data: HashMap<String, String> = bridge::custom_data(stack);
    data.insert(STORED.into(), lp.to_string());
    bridge::set_custom_data(stack, &data, None);
}

pub(crate) fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some((slot, mut item)) = bound::SLOTS.into_iter().find_map(|slot| {
        let item = living.equipment(&*host, slot)?;
        (item.item().id(&*host) == PACK).then_some((slot, item))
    }) else {
        return;
    };
    let Some(time) = Game::new(&mut *host).map(|game| game.game_time()) else {
        return;
    };
    let stored = stored_lp(&item);
    let health = living.health(&*host).unwrap_or(0.0);
    let max = living.max_health(&*host).unwrap_or(0.0);
    if !bloodpack::due(time) || !bloodpack::fills(health, max, stored) {
        return;
    }
    set_stored(&mut item, bloodpack::after_tick(stored));
    if living.set_equipment(host, slot, Some(item)).is_err() {
        return;
    }
    if let Some(mut game) = Game::new(host).map(|game| game.with_player(player.uuid(), None)) {
        network::hurt(&mut game, 1.0);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(PACK);
    r.item_part(key, Pack);
}
