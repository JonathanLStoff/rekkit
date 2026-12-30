use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;

use super::network;

const ORB: &str = "blood_magic:orb_of_testing";

const GIVE: i32 = 1_000_000;

struct Orb;

#[mod_api::horizon_part]
impl ItemPart for Orb {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let fresh = network::owner_of(event.stack).is_none();
        let mut stack = event.stack.clone();
        if !network::bind(&mut stack, ORB, Owner(event.player), &name, true) {
            return None;
        }
        if fresh {
            let held = game.stack(&stack);
            game.set_held(&held);
        }
        let owner = network::owner_of(&stack)?.owner;
        let sneaking = game.is_sneaking();
        network::update(|table| {
            if sneaking {
                let lp = table.lp(owner);
                table.syphon(owner, lp);
            } else {
                table.add_from_orb(owner, GIVE, i32::MAX);
            }
        })?;
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(ORB);
    r.item_part(key, Orb);
}
