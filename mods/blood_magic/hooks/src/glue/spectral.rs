use mod_api::*;
use rekkit_hooks::Game;

use super::{acts, sigil};

const PHASE: &str = "blood_magic:spectral_block";
const CONTAINER: &str = "blood_magic:spectral_container";
const AIR: &str = "minecraft:air";

const TICKS: &str = "ticksRemaining";

const HELD: &str = "Item";

pub fn register(r: &mut dyn Registrar) {
    let phase = r
        .block_entity_type("spectral_block")
        .blocks(&["spectral_block"])
        .build();
    if let Err(error) = r.block_entity_part(&phase, PhaseBlock) {
        log::error!("{PHASE}: {error:?}");
    }
    let container = r
        .block_entity_type("spectral_container")
        .blocks(&["spectral_container"])
        .build();
    if let Err(error) = r.block_entity_part(&container, Holder) {
        log::error!("{CONTAINER}: {error:?}");
    }
}

fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => *v,
        _ => 0,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn held(nbt: &Compound) -> Option<String> {
    let Some(Tag::String(id)) = nbt.get(&HELD.into()) else {
        return None;
    };
    id.to_string().ok().filter(|id| !id.is_empty())
}

pub fn create_phase(game: &mut Game<'_>, player: u128, pos: [i32; 3], duration: i32) -> bool {
    let block = game.native_block(pos);
    if !matches!(
        block.as_str(),
        AIR | "minecraft:cave_air" | "minecraft:void_air"
    ) || !sigil::may_change(game, player, pos)
        || !game.set_block(pos, PHASE)
    {
        return false;
    }
    game.native_with_mod_block_entity(pos, |entity| put_int(&mut entity.nbt, TICKS, duration));
    game.sync(pos);
    true
}

pub fn refresh_phase(game: &mut Game<'_>, pos: [i32; 3], duration: i32) -> bool {
    if game.native_block(pos) != PHASE {
        return false;
    }
    game.native_with_mod_block_entity(pos, |entity| {
        if int(&entity.nbt, TICKS) < duration {
            put_int(&mut entity.nbt, TICKS, duration);
        }
    });
    true
}

pub fn contain(game: &mut Game<'_>, pos: [i32; 3], duration: i32) -> bool {
    let block = game.native_block(pos);
    if block == AIR || block == CONTAINER || game.host.block_entity(game.level, pos).is_some() {
        return false;
    }
    let state = game.level.block_state(&*game.host, pos);
    let Some(block) = state.and_then(|state| game.host.block_state_string(state)) else {
        return false;
    };
    if !game.set_block(pos, CONTAINER) {
        return false;
    }
    let stored = game.native_with_mod_block_entity(pos, |entity| {
        entity
            .nbt
            .insert(HELD.into(), Tag::String(block.as_str().into()));
        put_int(&mut entity.nbt, TICKS, duration);
    });
    if stored.is_none() {

        acts::set_state(game, pos, &block);
        return false;
    }
    game.sync(pos);
    true
}

struct PhaseBlock;

#[mod_api::horizon_part]
impl BlockPart for PhaseBlock {

    fn can_be_replaced(
        &self,
        _: &dyn LevelHost,
        event: &mut CanBeReplacedEvent<'_>,
    ) -> Option<bool> {
        event.stack?;
        Some(event.context.replace_clicked && !event.context.sneaking)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PhaseBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != PHASE {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let left = int(&event.entity.nbt, TICKS) - 1;
        if left > 0 {
            put_int(&mut event.entity.nbt, TICKS, left);
            *event.reply = BlockEntityTickReply::Changed;
        } else {
            game.set_block(pos, AIR);
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

struct Holder;

#[mod_api::horizon_part]
impl BlockPart for Holder {}

#[mod_api::horizon_part]
impl BlockEntityPart for Holder {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != CONTAINER {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let left = int(&event.entity.nbt, TICKS) - 1;
        if left > 0 {
            put_int(&mut event.entity.nbt, TICKS, left);
            *event.reply = BlockEntityTickReply::Changed;
            return;
        }
        let back = held(&event.entity.nbt).unwrap_or_else(|| AIR.into());
        acts::set_state(&mut game, pos, &back);
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}
