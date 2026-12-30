//! The stencil in a player's hand and in chests. Its kind (`base::kind`) is its pattern.

use mod_api::serde_json::json;
use mod_api::*;
use ox::base::config::settings;
use ox::paint::layers::Stencil;
use ox::paint::stencil::{WEIGHT, is_loot, takes};
use rekkit_hooks::game::Game;

use super::canvas::{self, STENCIL};
use crate::base::kind;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let stencil = r.item_key(STENCIL);
    r.item_part(stencil, Held);
}

/// The creeper face, kind 0, is the plain item.
pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    if event.item == STENCIL {
        kind::plain(event);
    }
}

/// Asked when the tables load: a change of the setting counts from the next `/reload` on.
pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    if !is_loot(event.id, settings().loot.stencil) {
        return;
    }
    let pool = event
        .table
        .get_mut("pools")
        .and_then(|pools| pools.get_mut(0));
    let entries = pool.and_then(|pool| pool.get_mut("entries"));
    let Some(entries) = entries.and_then(|entries| entries.as_array_mut()) else {
        log::warn!("{} has no pool for {STENCIL}", event.id);
        return;
    };
    entries.extend(Stencil::ALL.map(|stencil| {
        json!({
            "type": "minecraft:item",
            "name": STENCIL,
            "weight": WEIGHT,
            "modifier": [
                {
                    "type": "minecraft:set_components",
                    "components": {
                        "minecraft:custom_model_data": {
                            "floats": [ox::base::kind::write(stencil.number())],
                        },
                    },
                },
                {
                    "type": "minecraft:set_count",
                    "count": { "type": "minecraft:uniform", "min": 1.0, "max": 2.0 },
                },
            ],
        })
    }));
}

struct Held;

#[mod_api::horizon_part]
impl ItemPart for Held {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let kind = kind::of(event.stack);
        let taken = match host {
            // Only so that the hand moves at once.
            HostSide::Client(host) => {
                let level = host.client_session().client_level()?;
                takes(kind, &level.block(&*host, event.pos)?.id(&*host))
            }
            HostSide::Server(host) => used(host, event, kind)?,
        };
        taken.then_some(InteractionResult::Success)
    }
}

/// False where the click may still do something else.
fn used(host: &mut dyn ServerHost, event: &UseOnEvent<'_>, kind: u32) -> Option<bool> {
    let side = canvas::side_of(event.face)?;
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let taken = takes(kind, &game.native_block(event.pos));
    // As in the original, one of no pattern still makes the canvas.
    canvas::make(&mut game, event.pos);
    let Some(stencil) = Stencil::of_number(kind) else {
        return Some(false);
    };
    if canvas::lay_stencil(&mut game, event.pos, side, stencil) && !game.is_creative() {
        let left = event.stack.clone().shrink(1);
        let player = game.host.player(event.player)?.entity();
        let living = game.host.living(player)?;
        let _ = living.set_hand_item(game.host, event.hand, left);
    }
    Some(taken)
}
