use mod_api::*;
use rekkit_hooks::Game;

use super::machine::{self, FILLER};
use super::missile;
use super::sentry::railgun;

const CELLS: &str = "cells";

const EMIT_ALL: &str = "emitAll";
const RADAR: &str = "rustbm:radar_station";
const RAILGUN: &str = "rustbm:railgun";
const PLATFORM: &str = "rustbm:launcher_platform_";
const FRAME: &str = "rustbm:launcher_support_frame_";

fn look(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<(String, Compound)> {
    let id = level.block(host, at)?.id(host);
    let data = host
        .block_entity(level, at)
        .and_then(|entity| entity.data(host));
    Some((id, data.unwrap_or_default()))
}

fn cells_of(at: [i32; 3], id: &str, nbt: &Compound) -> Option<Vec<[i32; 3]>> {
    if id == RADAR {
        let [x, y, z] = at;
        return Some(
            (-1..=1)
                .flat_map(|dx| (-1..=1).map(move |dz| [x + dx, y + 1, z + dz]))
                .collect(),
        );
    }
    if id == RAILGUN {
        return Some(vec![[at[0], at[1] + 1, at[2]]]);
    }
    if !(id.starts_with(PLATFORM) || id.starts_with(FRAME)) {
        return None;
    }
    match nbt.get(&CELLS.into()) {
        Some(Tag::IntArray(flat)) => Some(flat.as_chunks::<3>().0.to_vec()),
        _ => None,
    }
}

fn owner(
    look: impl Fn([i32; 3]) -> Option<(String, Compound)>,
    cell: [i32; 3],
) -> Option<[i32; 3]> {
    let [x, y, z] = cell;
    for dy in 0..=3 {
        for dx in -2..=2 {
            for dz in -2..=2 {
                let at = [x + dx, y - dy, z + dz];
                let Some((id, nbt)) = look(at) else {
                    continue;
                };
                if cells_of(at, &id, &nbt).is_some_and(|cells| cells.contains(&cell)) {
                    return Some(at);
                }
            }
        }
    }
    None
}

fn owner_in(game: &Game, cell: [i32; 3]) -> Option<[i32; 3]> {
    owner(|at| look(&*game.host, game.level, at), cell)
}

struct Filler;

#[mod_api::horizon_part]
impl BlockPart for Filler {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        let base = owner_in(&game, event.click.pos)?;
        if game.native_block(base) == RAILGUN {
            return railgun::click(host, base, event.click.player);
        }
        game.open_menu(base, player)
            .then_some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let base = owner_in(&game, event.click.pos)?;
        let kind = game.native_block(base);
        if kind == RADAR {
            if !machine::is_wrench(&game.item_id(held.item())) {
                return None;
            }
            game.native_with_mod_block_entity(base, |entity| {
                let on = !machine::flag(&entity.nbt, EMIT_ALL);
                machine::set_flag(&mut entity.nbt, EMIT_ALL, on);
            })?;
            return Some(InteractionResult::Success);
        }
        if !kind.starts_with(PLATFORM) {
            return None;
        }
        insert(&mut game, base).then_some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let level = host.level(event.dimension.key().id())?;
        let BlockPos { x, y, z } = event.pos;
        let base = owner(|at| look(host, level, at), [x, y, z])?;
        let key = host.item_key(&Identifier::parse(&look(host, level, base)?.0).ok()?)?;
        Some(ItemStack::of(key))
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let player = host.acting_player().map(|player| player.uuid());
        let mut game = Game::new(host)?;
        let base = owner_in(&game, event.pos)?;
        if let Some(player) = player {
            game = game.with_player(player, None);
        }
        let drop = !game.is_creative();

        if let Err(error) = game.level.destroy_block(game.host, base, drop, None, false) {
            log::error!(
                "a filler at {:?} could not break its machine: {error:?}",
                event.pos
            );
        }
        None
    }
}

fn insert(game: &mut Game, base: [i32; 3]) -> bool {
    let Some(mut one) = game.held().cloned() else {
        return false;
    };
    if missile::item_of(&one.item).is_none() || game.item_slot(base, 0).is_some() {
        return false;
    }
    one.count = 1;
    let Some(engine) = game.engine(&one) else {
        return false;
    };
    if !game.set_item_slot(base, 0, Some(engine)) {
        return false;
    }
    game.consume_held();
    true
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(FILLER);
    r.block_part(block, Filler);
}
