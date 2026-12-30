//! Draws the wand floating over the infusion altar and makes the motes that stream to it from its sources
//! (`tc::render::infusion_altar`). The wand and the sources are in what the altar sends its clients.
//!
//! Which sources are in use only a client knows whose player looks into the altar, as in the original: it finds the
//! recipe in the slots it sees. It keeps them when the screen closes, so the streams go on.

use std::sync::{Mutex, PoisonError};

use mod_api::*;
use rekkit_hooks::{bridge, game, machine};
use tc::aspects::table::Facts;
use tc::infusion_altar::sources::Source;
use tc::infusion_altar::structure::ALTAR;
use tc::infusion_altar::{GRID, OUTPUT, WAND, WAND_KEY};
use tc::items::wand_vis::CastingWand;
use tc::recipes::book::grid_item;
use tc::recipes::grid::CraftGrid;
use tc::render::devices::WAND_SCALE;
use tc::render::infusion_altar::{BOUNDS, MIDDLE, ONE_IN, end, flowing, hang, start};

use super::infusion_altar_sources as sources;
use crate::glue::aspect_table::GameFacts;
use crate::glue::client::{particle_light, particles};
use crate::glue::items::casting_wand;
use crate::glue::{recipe_types, research};

/// The sources in use of the altars this client's player looked into, as they were then.
static IN_USE: Mutex<Vec<(BlockEntityRef, Vec<Source>)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    // By its type: the client's tick is not asked by block.
    let altar = r.block_entity_type_key(ALTAR);
    if let Err(error) = r.block_entity_part(&altar, AltarLook) {
        log::error!("no wand and no streams are drawn on infusion altars: {error:?}");
    }
}

/// Notes what is in use of `altar`, and forgets altars that are gone.
fn note<A: PartialEq>(
    noted: &mut Vec<(A, Vec<Source>)>,
    altar: A,
    in_use: Vec<Source>,
    is_gone: impl Fn(&A) -> bool,
) {
    noted.retain(|(other, _)| *other != altar && !is_gone(other));
    if !in_use.is_empty() {
        noted.push((altar, in_use));
    }
}

/// The sources the infusion in the open menu draws from; none if its wand cannot pay the vis, or if the grid makes
/// something else.
fn in_use(host: &dyn ClientHost, altar: BlockEntityRef) -> Option<Vec<Source>> {
    let menu = host.screen_menu()?;
    let slot = |slot| menu.slot(host, slot).flatten();
    let wand = slot(WAND)?;
    CastingWand::from_id(&wand.item().id(host))?;

    let mut craft = CraftGrid::default();
    for (cell, stack) in craft.cells.iter_mut().zip(GRID.map(slot)) {
        *cell = stack.map(|stack| grid_item(&bridge::stack(&game::seen(host, &stack))));
    }
    if craft.cells.iter().all(Option::is_none) {
        return None;
    }
    let (list, known) = (research::list(host), research::client_known());
    let facts = GameFacts(host);
    let book = recipe_types::client_book(host);
    let recipe = book.find_infusion(
        &craft,
        |key| known.is_complete(&list, key),
        |item, tag| facts.in_tag(item, tag),
    )?;
    // Vanilla's and arcane results come first.
    if slot(OUTPUT).is_some_and(|made| made.item().id(host) != recipe.output.item_id) {
        return None;
    }
    let vis = i32::try_from(recipe.vis).unwrap_or(i32::MAX);
    if !casting_wand::has_charge(host, host.local_player()?, &wand, vis) {
        return None;
    }
    Some(sources::load(&altar.data(host)?).used(&recipe.aspects))
}

struct AltarLook;

#[mod_api::horizon_part]
impl BlockPart for AltarLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarLook {
    /// Draws nothing: only here is it known which altar the open menu is of.
    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let altar = event.pos.and_then(|pos| {
            let level = host.level(host.dimension())?;
            host.block_entity(level, pos)
        });
        let Some(altar) = altar else {
            return;
        };
        let used = in_use(host, altar).unwrap_or_default();
        let mut noted = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
        note(&mut noted, altar, used, |other| other.data(host).is_none());
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let used = {
            let noted = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
            let mut noted = noted.iter();
            noted
                .find(|(altar, _)| *altar == event.block_entity)
                .map(|(_, used)| used.clone())
        };
        let Some(used) = used else {
            return;
        };
        let now = sources::load(&event.entity.nbt);
        for source in used.iter().filter_map(|noted| flowing(noted, &now)) {
            if particles::below(ONE_IN) == 0 {
                let from = start(source.pos, particles::draws());
                let to = end(event.pos, particles::draws());
                particle_light::essentia_arc(host, from, to, source.aspect.color());
            }
        }
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = BOUNDS;
    }

    /// Only the north-west part has a wand.
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let wand: Option<String> = machine::get(&event.entity.nbt, WAND_KEY).flatten();
        let stack = wand.and_then(|id| {
            CastingWand::from_id(&id)?;
            ItemStack::new(host.item_key(&Identifier::parse(&id).ok()?)?, 1)
        });
        let Some(stack) = stack else {
            return;
        };
        let draw = &mut *event.draw;
        let hang = hang(draw.animation_time());
        draw.translate(hang.corner);
        draw.rotate_about([1.0, 0.0, 0.0], hang.tilt, [0.0; 3]);
        draw.translate(MIDDLE);
        // The picture faces north, which the tilt turns up.
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        draw.scale(WAND_SCALE);
        draw.item(&stack, ItemDisplayContext::None, None, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::aspects::aspect::Aspect;

    #[test]
    fn an_altars_sources_are_kept_until_it_uses_others_or_is_gone() {
        let motion = Source {
            aspect: Aspect::Motion,
            amount: 12,
            pos: [1; 3],
        };
        let vision = Source {
            aspect: Aspect::Vision,
            ..motion
        };
        let mut noted = Vec::new();
        let all_there = |_: &char| false;
        note(&mut noted, 'a', vec![motion], all_there);
        note(&mut noted, 'b', vec![motion], all_there);
        note(&mut noted, 'a', vec![vision], all_there);
        assert_eq!(noted, [('b', vec![motion]), ('a', vec![vision])]);
        note(&mut noted, 'a', Vec::new(), all_there);
        assert_eq!(noted, [('b', vec![motion])]);
        note(&mut noted, 'c', vec![vision], |other| *other == 'b');
        assert_eq!(noted, [('c', vec![vision])]);
    }
}
