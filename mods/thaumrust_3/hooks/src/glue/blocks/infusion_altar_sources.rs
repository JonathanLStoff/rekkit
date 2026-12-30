//! The infusion altar's search for aspects in the crucibles, alembics and warded jars around it.
//!
//! For the altar's block entity (`infusion_altar`): [`tick`] each tick, [`find`] when the grid changes and after a
//! result was taken, [`take`] when one is, and [`load`] and [`store`] for what clients draw. `pos` is always the
//! north-west part (`infusion_altar_structure::first`).

use super::{alembic, crucible, warded_jar};
use mod_api::*;
use rekkit_hooks::{Game, machine};
use std::sync::OnceLock;
use tc::aspects::list::AspectList;
use tc::infusion_altar::sources::{KEY, Source, Sources, is_due, places};

#[derive(Clone, Copy)]
enum Kind {
    Crucible,
    Alembic,
    Jar,
}

static KINDS: OnceLock<[(BlockKey, Kind); 3]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KINDS.set([
        (r.block_key(tc::crucible::BLOCK), Kind::Crucible),
        (r.block_key(tc::alembic::BLOCK), Kind::Alembic),
        (r.block_key(tc::warded_jar::BLOCK), Kind::Jar),
    ]);
}

/// The kind of source at `pos`; none also where the chunk is not loaded. Compares keys, not names: a search asks
/// for 6875 places.
fn kind(game: &Game, pos: [i32; 3]) -> Option<Kind> {
    let block = game.level.block(&*game.host, pos)?;
    let mut kinds = KINDS.get()?.iter();
    kinds.find(|(key, _)| *key == block).map(|(_, kind)| *kind)
}

fn held(game: &mut Game, pos: [i32; 3]) -> Option<AspectList> {
    match kind(game, pos)? {
        Kind::Crucible => crucible::get(game, pos).map(|it| it.aspects().clone()),
        Kind::Alembic => alembic::get(game, pos).map(|it| it.aspects()),
        Kind::Jar => warded_jar::get(game, pos).map(|it| it.aspects()),
    }
}

/// `TileInfusionWorkbench#findSources`: the best source of each aspect around the altar at `pos`.
pub fn find(game: &mut Game, pos: [i32; 3]) -> Sources {
    let mut sources = Sources::default();
    for at in places(pos) {
        if let Some(held) = held(game, at) {
            sources.offer(at, &held);
        }
    }
    sources
}

/// Looks again when it is time. `in_use`: `sources::in_use` of the altar's slots. True when `sources` changed: the
/// result must be made anew and the clients told.
pub fn tick(game: &mut Game, pos: [i32; 3], in_use: bool, sources: &mut Sources) -> bool {
    if !in_use || !is_due(game.game_time()) {
        return false;
    }
    let found = find(game, pos);
    let changed = found != *sources;
    *sources = found;
    changed
}

/// Takes the aspects of one craft, each from its linked source by itself: one that went or no longer has enough
/// gives nothing, and the others still pay. What is left in a crucible spills at its next tick.
pub fn take(game: &mut Game, sources: &Sources, required: &AspectList) {
    sources.charge(required, |part| {
        if !take_part(game, part) {
            log::debug!("a source of the altar went or ran low since the search: {part:?}");
        }
    });
}

fn take_part(game: &mut Game, part: Source) -> bool {
    let Source {
        aspect,
        amount,
        pos,
    } = part;
    match kind(game, pos) {
        Some(Kind::Crucible) => crucible::take(game, pos, aspect, amount),
        Some(Kind::Alembic) => alembic::take(game, pos, aspect, amount),
        Some(Kind::Jar) => warded_jar::take(game, pos, aspect, amount),
        None => false,
    }
}

/// The sources in the altar's block entity, on both sides; none before the first search.
pub fn load(nbt: &Compound) -> Sources {
    machine::get(nbt, KEY).unwrap_or_default()
}

/// Puts the sources into the altar's block entity; false if they could not be written.
pub fn store(nbt: &mut Compound, sources: &Sources) -> bool {
    machine::put(nbt, KEY, sources)
}
