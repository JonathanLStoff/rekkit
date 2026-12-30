//! The arcane bellows: placing, falling off, the push for a vanilla furnace, and the pump on the client.
//!
//! Where they look is the state's `facing`. Saved besides: whether that was a vanilla furnace when they were
//! placed. The crucible and the infernal furnace count the bellows around them themselves.

use std::hash::{BuildHasher, RandomState};

use mod_api::*;
use rekkit_hooks::Game;
use tc::bellows::{
    BLOCK, Cell, Click, Facing, PART, Pumps, WHEEZE, WHEEZE_VOLUME, click, due, holds, pushed,
    turn, wheeze_pitch,
};

/// The bags this client sees, by position: draw one `PUMPS.inflation(&pos)` full.
pub static PUMPS: Pumps<[i32; 3], BlockEntityRef> = Pumps::new();

const FACING: &str = "facing";
/// Saved, as the original names it.
const ON_FURNACE: &str = "onVanillaFurnace";
/// A vanilla furnace's progress in its data.
const PROGRESS: &str = "cooking_time_spent";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, BellowsBlock);
    let entity = r.block_entity_type("arcane_bellows");
    let entity = entity.blocks(&["arcane_bellows"]).build();
    if let Err(error) = r.block_entity_part(&entity, BellowsEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

fn side(direction: Direction) -> Option<Facing> {
    match direction {
        Direction::North => Some(Facing::North),
        Direction::South => Some(Facing::South),
        Direction::West => Some(Facing::West),
        Direction::East => Some(Facing::East),
        _ => None,
    }
}

/// The block at `pos`, for the hooks that see one level.
fn cell(level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> Cell {
    level.block_state(pos).map_or(Cell::Other, |state| {
        let part = level.state_property(state, PART);
        Cell::of(level.state_block(state).unwrap_or_default(), part)
    })
}

/// `right_click_block`, before the clicked block's own use: bellows go on a furnace without opening it, and a
/// click where they cannot go does nothing. True to cancel.
pub fn clicked(host: &HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> bool {
    let host: &dyn Host = match host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let held = event.click.stack;
    if !held.is_some_and(|stack| stack.item().id(host) == BLOCK) {
        return false;
    }
    let Some(level) = host.level(event.click.dimension.key().id()) else {
        return false;
    };
    let world = |pos: [i32; 3]| {
        let block = level.block(host, pos).map(|block| block.id(host));
        let part = level.block_property(host, pos, PART);
        Cell::of(block.as_deref().unwrap_or_default(), part.as_deref())
    };
    match click(
        world,
        event.click.pos,
        Facing::from_step(event.click.hit.face),
    ) {
        Click::Refused => {
            *event.cancellation_result = InteractionResult::Fail;
            true
        }
        Click::Place => {
            *event.use_block = TriState::False;
            false
        }
        Click::Normal => false,
    }
}

/// Two random numbers in 0..1, for what only this client sees and hears.
fn rolls() -> [f32; 2] {
    let bits = RandomState::new().hash_one(0u8);
    [bits as u16, (bits >> 16) as u16].map(|bits| f32::from(bits) / 65536.0)
}

struct BellowsBlock;

#[mod_api::horizon_part]
impl BlockPart for BellowsBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let world = |pos| cell(level, pos);
        let BlockPos { x, y, z } = event.context.pos;
        let pos = [x, y, z];
        let toward = side(event.context.face).map(Facing::opposite);
        if !toward.is_some_and(|toward| holds(world, pos, toward)) {
            return Some(None);
        }
        let facing = turn(world, pos)?;
        let states = level.block_states();
        Some(event.state.with(&states, FACING, facing.name()).ok())
    }

    /// However they were placed, they turn to what they serve.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        let facing = turn(|at| cell(level, at), pos).map(Facing::name);
        if let Some(facing) = facing
            && level.state_property(event.state, FACING) != Some(facing)
        {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block_property(pos, FACING, facing, flags.bits());
        }
        Flow::Continue
    }

    /// They fall off when what they look at is gone.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        // Asked before they are in the world too, when they have not turned yet.
        let placed = level.block_state(pos)?;
        if level.state_block(placed) != Some(BLOCK) {
            return None;
        }
        let facing = Facing::from_name(level.state_property(event.state, FACING)?)?;
        if holds(|at| cell(level, at), pos, facing) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

struct BellowsEntity;

#[mod_api::horizon_part]
impl BlockPart for BellowsEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for BellowsEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let facing = game.native_block_property(event.pos, FACING);
        let Some(facing) = facing.as_deref().and_then(Facing::from_name) else {
            return;
        };
        let served = facing.from(event.pos, 1);
        let on_furnace = match event.entity.nbt.get(&ON_FURNACE.into()) {
            Some(Tag::Byte(on)) => *on != 0,
            // Their first tick: they have just been placed.
            _ => {
                let on = Cell::of(&game.native_block(served), None) == Cell::Furnace;
                let saved = Tag::Byte(i8::from(on));
                event.entity.nbt.insert(ON_FURNACE.into(), saved);
                *event.reply = BlockEntityTickReply::Changed;
                on
            }
        };
        if !on_furnace {
            return;
        }
        // `data` is not saved, as the delay was not.
        event.entity.data.resize(1, 0);
        *event.reply = BlockEntityTickReply::Changed;
        if due(&mut event.entity.data[0]) {
            push(&mut game, served);
        }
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
        let alive = |of: &BlockEntityRef| of.position(&*host).is_some();
        if PUMPS.tick(event.pos, event.block_entity, alive, || rolls()[0]) {
            let at = event.pos.map(|at| f64::from(at) + 0.5);
            let [a, b] = rolls();
            let mut sound = SoundPlay::at(WHEEZE, SoundSource::Blocks, at);
            sound.volume = WHEEZE_VOLUME;
            sound.pitch = wheeze_pitch(a, b);
            host.play_local_sound(&sound, 0);
        }
    }
}

/// One more tick of progress for the vanilla furnace at `pos`, if there is one at work.
fn push(game: &mut Game, pos: [i32; 3]) {
    if Cell::of(&game.native_block(pos), None) != Cell::Furnace {
        return;
    }
    let Some(furnace) = game.host.block_entity(game.level, pos) else {
        return;
    };
    let data = furnace.data(&*game.host);
    let progress = match data.as_ref().and_then(|data| data.get(&PROGRESS.into())) {
        Some(Tag::Int(progress)) => *progress,
        Some(Tag::Short(progress)) => i32::from(*progress),
        _ => return,
    };
    if let Some(progress) = pushed(progress) {
        let mut data = Compound::default();
        data.insert(PROGRESS.into(), Tag::Int(progress));
        if let Err(error) = furnace.merge_data(game.host, data) {
            log::error!("{BLOCK}: the furnace at {pos:?} was not hurried: {error:?}");
        }
    }
}
