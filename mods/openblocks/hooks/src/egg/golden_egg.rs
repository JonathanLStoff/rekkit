//! The golden egg in the world (`BlockGoldenEgg`, `TileEntityGoldenEgg`): whose it is, its stages,
//! and its hatching. What it lifts is in `golden_egg_lift`, how it looks in `golden_egg_draw`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::egg::golden_egg::{BLAST, GOLDEN_EGG, STAGE, middle};
use ox::egg::golden_egg_stages::{self as stages, Stage};
use ox::egg::mini_me::{Profile, parsed, written};
use rekkit_hooks::game::Game;

use super::{golden_egg_draw, golden_egg_lift, mini_me};
use crate::paint::paint_brush::number;

const OWNER: &str = "Owner";

/// An egg by its dimension and place.
type Place = (String, [i32; 3]);

/// Each egg's count of ticks. Never saved, as in the original: one that is loaded begins at 0.
static TICKS: LazyLock<Mutex<HashMap<Place, i32>>> = LazyLock::new(Mutex::default);
/// Those that burst at the end of this tick: not while the game goes through its blocks.
static HATCHING: Mutex<Vec<(Place, Option<Profile>)>> = Mutex::new(Vec::new());

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn place(level: LevelRef, pos: [i32; 3]) -> Place {
    (level.dimension_id().to_owned(), pos)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("goldenegg")
        .blocks(&["goldenegg"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, GoldenEgg) {
        log::error!("{GOLDEN_EGG}: {error:?}");
    }
}

pub fn server_stopped() {
    lock(&TICKS).clear();
    lock(&HATCHING).clear();
}

pub fn stage_of(data: &Compound) -> Stage {
    Stage::numbered(number(data, STAGE).unwrap_or(0))
}

// ---- a saved profile -------------------------------------------------------

/// As the originals save one (`NBTUtil.func_152460_a`).
pub fn write_owner(data: &mut Compound, owner: &Profile) {
    let mut saved = Compound::new();
    if let Some(name) = &owner.name {
        saved.insert("Name".into(), Tag::String(name.as_str().into()));
    }
    saved.insert("Id".into(), Tag::String(written(owner.id).as_str().into()));
    data.insert(OWNER.into(), Tag::Compound(saved));
}

fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string().ok(),
        _ => None,
    }
}

/// The owner in saved data, in one of the original's forms with a UUID.
pub fn read_owner(data: &Compound) -> Option<Profile> {
    if let Some(id) = text(data, "OwnerUUID") {
        let id = parsed(&id)?;
        return Some(Profile { id, name: None });
    }
    match data.get(&OWNER.into()) {
        Some(Tag::Compound(saved)) => Some(Profile {
            id: parsed(&text(saved, "Id")?)?,
            name: text(saved, "Name"),
        }),
        _ => None,
    }
}

// ---- the block -------------------------------------------------------------

struct GoldenEgg;

#[mod_api::horizon_part]
impl BlockPart for GoldenEgg {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let placer = event
            .placer
            .and_then(|placer| host.living(placer)?.player(&*host));
        let Some(player) = placer else {
            return;
        };
        let owner = Profile {
            id: player.uuid(),
            name: player.name(&*host),
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |egg| write_owner(&mut egg.nbt, &owner));
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GoldenEgg {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::new();
        data.insert(STAGE.into(), Tag::Int(Stage::default().number()));
        Some(data)
    }

    /// A client needs the stage only.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::new();
        let stage = stage_of(&event.entity.nbt);
        sent.insert(STAGE.into(), Tag::Int(stage.number()));
        Some(sent)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        if let HostSide::Server(_) = host {
            lock(&TICKS).remove(&place(event.level, event.pos));
        }
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let (level, pos) = (game.level, event.pos);
        let stage = stage_of(&event.entity.nbt);
        if stage == Stage::Floating {
            golden_egg_lift::try_one(game.host, level, pos);
        }
        let roll = level.with_random(game.host, |random| random.next_double());
        let place = place(level, pos);
        let next = {
            let mut all = lock(&TICKS);
            let ticks = all.entry(place.clone()).or_insert(0);
            stages::tick(stage, ticks, || roll.unwrap_or(1.0))
        };
        let Some(next) = next else {
            return;
        };
        event
            .entity
            .nbt
            .insert(STAGE.into(), Tag::Int(next.number()));
        *event.reply = BlockEntityTickReply::Changed;
        if next == Stage::Exploding {
            lock(&HATCHING).push((place, read_owner(&event.entity.nbt)));
        }
        game.sync(pos);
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
        _: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        golden_egg_draw::tick(event.pos, stage_of(&event.entity.nbt));
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        golden_egg_draw::reach(event.bounds);
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        golden_egg_draw::draw(event.pos, &mut *event.draw);
    }
}

// ---- hatching --------------------------------------------------------------

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension_id();
    let ready: Vec<_> = {
        let mut all = lock(&HATCHING);
        all.extract_if(.., |((dimension, _), _)| dimension == here)
            .collect()
    };
    for ((dimension, pos), owner) in ready {
        lock(&TICKS).remove(&(dimension, pos));
        hatch(host, level, pos, owner.unwrap_or_else(Profile::nobody));
    }
}

/// `TileEntityGoldenEgg.explode`: the egg goes without a trace, and what hatches comes after the
/// blast.
fn hatch(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], owner: Profile) -> Option<()> {
    // It may have been taken away since its own tick.
    if level.block(&*host, pos)?.id(&*host) != GOLDEN_EGG {
        return None;
    }
    let air = host.block_state_id("minecraft:air")?;
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, pos, air, flags) != Ok(true) {
        log::warn!("the golden egg at {pos:?} cannot hatch: it stays");
        return None;
    }
    let blast = level.explode(
        host,
        None,
        middle(pos),
        BLAST,
        false,
        ExplosionInteraction::Block,
        ExplosionSettings::default(),
    );
    if let Err(error) = blast {
        log::warn!("the golden egg at {pos:?} hatches without a blast: {error:?}");
    }
    mini_me::hatch(host, level, middle(pos), owner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_owner_comes_back_from_the_save() {
        let owner = Profile {
            id: 7,
            name: Some("Bob".into()),
        };
        for owner in [owner, Profile::nobody()] {
            let mut data = Compound::new();
            write_owner(&mut data, &owner);
            assert_eq!(read_owner(&data), Some(owner));
        }
    }

    #[test]
    fn reads_a_uuid_alone_and_no_nonsense() {
        let mut data = Compound::new();
        assert_eq!(read_owner(&data), None);
        let id = "d4d119aa-d410-488a-8734-0053577d4a1a";
        data.insert("OwnerUUID".into(), Tag::String(id.into()));
        assert_eq!(read_owner(&data), Some(Profile::nobody()));
        data.insert("OwnerUUID".into(), Tag::String("nobody".into()));
        assert_eq!(read_owner(&data), None);
    }
}
