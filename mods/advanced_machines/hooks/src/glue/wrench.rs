//! The wrench and the electric wrench (`ItemToolWrench`, `ItemToolWrenchElectric`) on the mod's
//! three machines.

use advanced_machines::{MACHINES, Machine};
use mod_api::*;
use rekkit_hooks::eu_machine::wrench::{ELECTRIC, REMOVE, is_wrench, wear};
use rekkit_hooks::{Game, Stack};

pub fn register(r: &mut dyn Registrar) {
    for (name, _) in MACHINES {
        let block = r.block_key(&format!("advanced_machines:{name}"));
        r.block_part(block, Wrenched);
    }
}

struct Wrenched;

#[mod_api::horizon_part]
impl BlockPart for Wrenched {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        let id = game.item_id(held.item());
        if !is_wrench(&id) {
            return None;
        }
        let pos = event.click.pos;
        let block = game.native_block(pos);
        Machine::from_id(&block)?;
        let mut game = game.with_player(event.click.player, Some(held));
        // ItemToolWrenchElectric.onItemUseFirst: the mode key (sneak here) makes it no wrench on a block.
        if id == ELECTRIC && game.is_sneaking() {
            return None;
        }
        let side = horizontal(event);
        let done = match side {
            Some(side) if game.native_block_property(pos, "facing").as_deref() != Some(side) => {
                let worn = wear(&mut game, &id, 1);
                if worn {
                    game.native_set_block_property(pos, "facing", side);
                }
                worn
            }
            _ => take(&mut game, pos, &id, &block),
        };
        if done {
            let center = pos.map(|c| f64::from(c) + 0.5);
            game.play_sound("inrustrialcraft_2:tools.wrench", center, 1.0, 1.0);
        }
        Some(InteractionResult::Success)
    }
}

/// The hit face's `facing` value; None for the top and the bottom.
fn horizontal(event: &UseItemOnEvent<'_>) -> Option<&'static str> {
    [
        (Direction::North, "north"),
        (Direction::South, "south"),
        (Direction::West, "west"),
        (Direction::East, "east"),
    ]
    .into_iter()
    .find(|(side, _)| side.normal() == event.click.hit.face)
    .map(|(_, name)| name)
}

/// Takes the machine down with nothing lost: the block itself drops, and the engine scatters what
/// its slots hold as the block goes.
fn take(game: &mut Game, pos: [i32; 3], id: &str, block: &str) -> bool {
    if !wear(game, id, REMOVE) {
        return false;
    }
    let own = Stack {
        item: block.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let mut drops = game.block_drops(pos);
    match drops.first_mut() {
        Some(first) => *first = own,
        None => drops.push(own),
    }
    game.set_block(pos, "minecraft:air");
    for drop in drops {
        game.pop_resource(pos, drop);
    }
    true
}
