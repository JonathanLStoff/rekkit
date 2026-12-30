//! The sponge on a stick in a player's hand.

use mod_api::*;
use ox::base::config::settings;
use ox::simple::spongeonastick::{BURNS, cell, soak};
use rekkit_hooks::game::Game;

use super::sponge::take;

const STICK: &str = "openblocks:spongeonastick";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let stick = r.item_key(STICK);
    r.item_part(stick, Stick);
}

struct Stick;

#[mod_api::horizon_part]
impl ItemPart for Stick {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let centre = event.pos;
            used(host, event.player, event.hand, event.stack, |_| {
                Some(centre)
            });
        }
        Some(InteractionResult::Success)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            used(host, event.player, event.hand, event.stack, |game| {
                game.feet().map(cell)
            });
        }
        Some(InteractionResult::Success)
    }
}

fn used(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    stack: &ItemStack,
    centre: impl FnOnce(&Game) -> Option<[i32; 3]>,
) -> Option<()> {
    let settings = settings();
    let entity = host.player(player)?.entity();
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let centre = centre(&game)?;
    let limit = settings.sponge.sponge_stick_use_count;
    let damage = i32::try_from(stack.damage()).unwrap_or(i32::MAX);
    let used = soak(
        centre,
        settings.sponge.sponge_stick_range,
        damage,
        limit,
        |at| take(&mut game, at),
    );
    if used.burnt {
        let left = entity.fire_ticks(&*game.host).unwrap_or(0);
        let _ = entity.set_remaining_fire_ticks(game.host, left.max(BURNS));
    }
    // As in the original, it never wears out in a creative player's hand.
    if game.is_creative() || used.damage == Some(damage) {
        return None;
    }
    let left = used.damage.and_then(|damage| {
        let mut stack = stack.clone();
        // The game refuses more damage than the item's own maximum, which the setting may be over.
        let limit = [("minecraft:max_damage".into(), Tag::Int(limit))];
        stack.apply_components(&limit.into()).ok()?;
        stack.set_damage(u32::try_from(damage).ok()?);
        Some(stack)
    });
    let living = game.host.living(entity)?;
    let _ = living.set_hand_item(game.host, hand, left);
    None
}
