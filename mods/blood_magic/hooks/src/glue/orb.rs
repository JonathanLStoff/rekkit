use blood_magic::network::orb_capacity;
use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;

use super::{network, registry};

const GIFT_LP: i32 = 200;
const HURT_HP: f32 = 2.0;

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
        let item = game.item_id(event.stack.item());
        let tier = registry::tier_of(&item)?;

        let mut stack = event.stack.clone();
        let fresh = network::owner_of(&stack).is_none();
        if !network::bind(&mut stack, &item, Owner(event.player), &name, true) {
            return None;
        }
        if fresh {
            let held = game.stack(&stack);
            game.set_held(&held);
        }
        let binding = network::owner_of(&stack)?;
        let holder = Owner(event.player);

        let entity = game
            .level
            .entity_by_uuid(&*game.host, EntityUuid(event.player))?;
        game.host.living(entity)?;

        let capacity = orb_capacity(tier);
        network::update(|net| {
            if binding.owner == holder {
                net.set_max_orb(binding.owner, tier);
            }
            net.add_from_orb(binding.owner, GIFT_LP, capacity)
        })?;

        if !game.is_creative() {
            network::hurt(&mut game, HURT_HP);
        }
        Some(InteractionResult::Success)
    }

    fn crafting_remainder(&self, _: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        *event.remainder = Some(event.stack.clone());
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, _) in registry::ORBS {
        let key = r.item_key(&format!("{}{name}", registry::NAMESPACE));
        r.item_part(key, Orb);
    }
}
