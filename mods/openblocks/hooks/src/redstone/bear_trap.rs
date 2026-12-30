//! The bear trap in the world: it catches, pins and lets go in its block entity's tick. Its block
//! state says how it stands, so clients and comparators read it there; who is caught is saved.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::redstone::bear_trap::{
    Caught, Hold, LEFT_JAW, NOTHING, Part, RIGHT_JAW, catches, closes, hold, holds_at, jaw, signal,
};
use rekkit_hooks::game::Game;
use rekkit_hooks::model_box::ModelBox;

use super::{Side, fallen, on_solid, truth};

const TRAP: &str = "openblocks:bear_trap";
const SPRITE: &str = "openblocks:models/beartrap";
const UNDEAD: &str = "minecraft:undead";
const ARTHROPOD: &str = "minecraft:arthropod";

const AXIS: &str = "axis";
const SHUT: &str = "is_shut";
const LOCKED: &str = "is_locked";
const CAUGHT: &str = "caught";

/// The caught mob's UUID, as its two halves; both or neither.
const MOB: [&str; 2] = ["trappedEntityMost", "trappedEntityLeast"];
/// The game time of the last opening, for the jaws on the clients.
const OPENED: &str = "opened";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let air = r.block_key("minecraft:air");
    let entity = r
        .block_entity_type("bear_trap")
        .blocks(&["bear_trap"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, BearTrap { air }) {
        log::error!("{TRAP}: {error:?}");
    }
}

type Place = (&'static str, [i32; 3]);

/// When each loaded trap's block entity ticked first. Not saved: a loaded trap counts anew.
static SINCE: LazyLock<Mutex<HashMap<Place, i64>>> = LazyLock::new(Mutex::default);

fn since() -> MutexGuard<'static, HashMap<Place, i64>> {
    SINCE.lock().unwrap_or_else(PoisonError::into_inner)
}

struct BearTrap {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for BearTrap {
    /// Only on top of a solid block, clicked from above.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = &event.context;
        if context.face != Direction::Up || !on_solid(level, context.pos) {
            return Some(None);
        }
        let axis = match Side::towards_player(context.yaw).name {
            "north" | "south" => "z",
            _ => "x",
        };
        Some(event.state.with(&level.block_states(), AXIS, axis).ok())
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down || on_solid(level, event.pos) {
            return None;
        }
        fallen(level, self.air)
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let locked = level.has_neighbor_signal([x, y, z]);
        // The next tick opens a trap that was locked shut.
        if (level.state_property(event.state, LOCKED) == Some("true")) != locked {
            level.set_block_property([x, y, z], LOCKED, truth(locked), 3);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let level = host.player(event.click.player)?.level(host)?;
        let mut game = Game::at(host, level);
        if is(&game, pos, SHUT) {
            let now = game.game_time();
            game.native_with_mod_block_entity(pos, |entity| forget(&mut entity.nbt, now));
            let locked = is(&game, pos, LOCKED);
            opened(&mut game, pos, locked);
        }
        Some(InteractionResult::Success)
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        event.output = level.state_property(event.state, CAUGHT).map_or(0, signal);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BearTrap {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        // In single player the client's copy loads in the same process.
        if let HostSide::Server(_) = host {
            since().remove(&(event.level.dimension_id(), event.pos));
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if !tick(&mut game, event.pos, &mut event.entity.nbt) {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(opened) = event.entity.nbt.get(&OPENED.into()) {
            sent.insert(OPENED.into(), opened.clone());
        }
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        let shut = state.contains("is_shut=true");
        let ticks = long(&event.entity.nbt, OPENED).map_or(f32::MAX, |opened| {
            (event.draw.game_time() - opened) as f32 + event.draw.partial()
        });
        let angle = jaw(shut, ticks).to_degrees();

        let draw = &mut *event.draw;
        draw.push();
        if state.contains("axis=x") {
            draw.rotate_about([0.0, 1.0, 0.0], 90.0, [0.5; 3]);
        }
        // The model is made upside down, its hinge 15 pixels under the top of the block.
        draw.translate([0.5, 1.0 / 16.0, 0.5]);
        draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
        draw_jaw(draw, &LEFT_JAW, -angle);
        draw_jaw(draw, &RIGHT_JAW, angle);
        draw.pop();
    }
}

fn draw_jaw(draw: &mut dyn BlockEntityDrawContext, parts: &[Part], angle: f32) {
    draw.push();
    draw.rotate_about([0.0, 0.0, 1.0], angle, [0.0; 3]);
    for part in parts {
        for (corners, uv) in ModelBox::new(part.at, part.size, part.offset).quads() {
            draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
        }
    }
    draw.pop();
}

/// One tick of the trap at `pos`. True when its saved data changed.
fn tick(game: &mut Game, pos: [i32; 3], nbt: &mut Compound) -> bool {
    let now = game.game_time();
    let place = (game.level.dimension_id(), pos);
    let known = since().get(&place).copied();
    let age = now - known.unwrap_or(now);
    let mut locked = is(game, pos, LOCKED);
    if known.is_none() {
        since().insert(place, now);
        // Placed beside power that was there before it (`onAdded`).
        let powered = game.native_neighbor_signal(pos) > 0;
        if powered != locked {
            locked = powered;
            game.native_set_block_property(pos, LOCKED, truth(locked));
        }
    }

    if !is(game, pos, SHUT) {
        return closes(false, locked, age) && catch(game, pos, nbt);
    }
    let caught = mob(nbt);
    let entity = caught.and_then(|uuid| game.level.entity_by_uuid(&*game.host, EntityUuid(uuid)));
    match (
        hold(caught.is_some(), entity.is_some(), locked, age),
        entity,
    ) {
        (Hold::Pin, Some(entity)) => {
            pin(game, entity, holds_at(pos));
            false
        }
        (Hold::Open, _) => {
            forget(nbt, now);
            opened(game, pos, locked);
            true
        }
        _ => false,
    }
}

/// Closes on the first mob in the trap's cell, if there is one.
fn catch(game: &mut Game, pos: [i32; 3], nbt: &mut Compound) -> bool {
    // An entity is in a cell when its box, a thousandth smaller, reaches into it.
    let low = pos.map(|v| f64::from(v) + 0.001);
    let high = pos.map(|v| f64::from(v) + 0.999);
    let level = game.level;
    let inside = level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default();
    for entity in inside {
        if game.host.mob(entity).is_none() {
            continue;
        }
        let Some(kind) = entity
            .kind(&*game.host)
            .map(|key| key.id(&*game.host).to_string())
        else {
            continue;
        };
        if !catches(&kind) {
            continue;
        }
        let Some(uuid) = entity.uuid(game.host) else {
            continue;
        };
        for (key, half) in MOB.into_iter().zip([(uuid >> 64) as i64, uuid as i64]) {
            nbt.insert(key.into(), Tag::Long(half));
        }
        let caught = Caught::of(
            game.host.entity_type_in_tag(&kind, UNDEAD),
            game.host.entity_type_in_tag(&kind, ARTHROPOD),
        );
        stand(game, pos, true, false, caught.name());
        sound(game, pos, "openblocks:beartrap.close");
        return true;
    }
    false
}

fn pin(game: &mut Game, entity: EntityRef, at: [f64; 3]) {
    if entity.position(&*game.host) != Some(at) {
        entity.teleport_to(game.host, at, None);
    }
    entity.set_velocity(game.host, [0.0; 3]);
}

/// The block's half of an opening; `forget` is the saved half.
fn opened(game: &mut Game, pos: [i32; 3], locked: bool) {
    stand(game, pos, false, locked, NOTHING);
    sound(game, pos, "openblocks:beartrap.open");
}

fn stand(game: &mut Game, pos: [i32; 3], shut: bool, locked: bool, caught: &str) {
    let axis = game.native_block_property(pos, AXIS);
    let state = [
        (AXIS, axis.as_deref().unwrap_or("x")),
        (SHUT, truth(shut)),
        (LOCKED, truth(locked)),
        (CAUGHT, caught),
    ];
    game.set_block_with(pos, TRAP, &state);
}

fn sound(game: &mut Game, pos: [i32; 3], name: &str) {
    game.play_sound(name, pos.map(|v| f64::from(v) + 0.5), 0.5, 1.0);
}

fn is(game: &Game, pos: [i32; 3], flag: &str) -> bool {
    game.native_block_property(pos, flag).as_deref() == Some("true")
}

fn mob(nbt: &Compound) -> Option<u128> {
    let [most, least] = MOB.map(|key| long(nbt, key));
    Some(u128::from(most? as u64) << 64 | u128::from(least? as u64))
}

fn forget(nbt: &mut Compound, now: i64) {
    for key in MOB {
        nbt.remove(&key.into());
    }
    nbt.insert(OPENED.into(), Tag::Long(now));
}

fn long(nbt: &Compound, key: &str) -> Option<i64> {
    match nbt.get(&key.into()) {
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}
