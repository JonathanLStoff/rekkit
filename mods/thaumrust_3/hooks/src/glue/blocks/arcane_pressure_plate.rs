//! The arcane pressure plate in the world: clicks, what stands on it, its redstone. The setting and whether it is
//! pressed are in the block state; owner and guests are saved by [`warding`].
//!
//! The hooks that hear of a step or of a due check see no entities: they queue, and the end of the level's tick
//! acts.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use crate::glue::blocks::held::{self, Queue};
use crate::glue::blocks::warding;
use mod_api::*;
use rekkit_hooks::Game;
use tc::arcane_pressure_plate::{
    BLOCK, CHANGED, CHECK_TICKS, PRESSED, RELEASED, Setting, Sound, Visitor, never_presses, sensed,
    signal, wait,
};
use tc::warding::Ward;

const POWERED: &str = "powered";
const SETTING: &str = "setting";

/// A dimension and a position in it.
type Place = (String, [i32; 3]);

/// Those to look at in this tick, and whether they were pressed when that was asked for.
static DUE: Mutex<Queue<bool>> = Mutex::new(Queue::new());

/// Pressed plates that are gone: the blocks around the one below must hear of it.
static GONE: Mutex<Queue<BlockState>> = Mutex::new(Queue::new());

/// When a pressed plate was pressed.
static SINCE: LazyLock<Mutex<HashMap<Place, i64>>> = LazyLock::new(Mutex::default);

/// Never held while the world changes: that calls the hooks here.
fn since() -> MutexGuard<'static, HashMap<Place, i64>> {
    SINCE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn place(dimension: &str, BlockPos { x, y, z }: BlockPos) -> Place {
    (dimension.to_string(), [x, y, z])
}

fn queue((dimension, pos): &Place, pressed: bool) {
    held::lock(&DUE).push_new(dimension, *pos, pressed);
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Plate);
}

pub fn stopped() {
    held::lock(&DUE).clear();
    held::lock(&GONE).clear();
    since().clear();
}

/// The end of a level's tick.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let gone = held::take(host, level, &GONE);
    let due = held::take(host, level, &DUE);
    let mut game = Game::at(host, level);
    for (pos, state) in gone {
        tell_below(&mut game, pos, state);
    }
    for (pos, pressed) in due {
        look(&mut game, pos, pressed);
    }
}

/// Presses the plate or lets it go (`setStateIfMobInteractsWithPlate`).
fn look(game: &mut Game, pos: [i32; 3], pressed: bool) {
    // Another entity, or a click, may have come first.
    let now = if pressed { "true" } else { "false" };
    if game.native_block(pos) != BLOCK
        || game.native_block_property(pos, POWERED).as_deref() != Some(now)
    {
        return;
    }
    let ward = warding::ward(&*game.host, game.level, pos).unwrap_or_default();
    let stood_on = stood_on(game, pos, setting(game, pos), &ward);
    if stood_on == pressed {
        return;
    }
    let (value, sound) = if stood_on {
        ("true", PRESSED)
    } else {
        ("false", RELEASED)
    };
    if !game.native_set_block_property(pos, POWERED, value) {
        return;
    }
    if let Some(state) = game.level.block_state(&*game.host, pos) {
        let to = NeighbourUpdate::Neighbours;
        // An error is a place that is not loaded.
        let _ = game.level.update_neighbors(game.host, pos, state, to);
        tell_below(game, pos, state);
    }
    play(game, pos, sound);
}

fn setting(game: &Game, pos: [i32; 3]) -> Setting {
    let value = game.native_block_property(pos, SETTING);
    Setting::from_property(value.as_deref().unwrap_or_default())
}

fn stood_on(game: &Game, pos: [i32; 3], setting: Setting, ward: &Ward) -> bool {
    let host: &dyn Host = &*game.host;
    let [low, high] = sensed(pos);
    let inside = game.level.entities_in(host, low, high).unwrap_or_default();
    inside.into_iter().any(|entity| {
        visitor(host, entity).is_some_and(|visitor| setting.pressed_by(ward, &visitor))
    })
}

/// None for what never presses a plate.
fn visitor(host: &dyn Host, entity: EntityRef) -> Option<Visitor> {
    if never_presses(&entity.kind(host)?.id(host)) {
        return None;
    }
    let Some(living) = host.living(entity) else {
        return Some(Visitor::Thing);
    };
    let Some(player) = living.player(host) else {
        return Some(Visitor::Mob);
    };
    let spectator = player.is_spectator(host) == Some(true);
    (!spectator).then(|| Visitor::Player(warding::person(host, player)))
}

/// The blocks around the one below, which a pressed plate powers.
fn tell_below(game: &mut Game, [x, y, z]: [i32; 3], state: BlockState) {
    let below = [x, y - 1, z];
    let to = NeighbourUpdate::Neighbours;
    // An error is a place that is not loaded.
    let _ = game.level.update_neighbors(game.host, below, state, to);
}

fn play(game: &mut Game, pos: [i32; 3], (sound, volume, pitch): Sound) {
    let [x, y, z] = pos.map(f64::from);
    let at = [x + 0.5, y + 0.1, z + 0.5];
    let source = SoundSource::Blocks;
    game.level
        .play_sound(game.host, sound, at, source, volume, pitch);
}

fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    let player = host.player(click.player)?;
    let user = warding::person(host, player);
    let ward = warding::ward(host, level, click.pos)?;
    let mut game = Game::at(host, level);
    let setting = setting(&game, click.pos).clicked(&ward, &user)?;
    if !game.native_set_block_property(click.pos, SETTING, setting.property()) {
        return None;
    }
    if let Err(error) = player.tell(game.host, Text::literal(setting.message())) {
        log::error!("a plate's message was not told: {error:?}");
    }
    play(&mut game, click.pos, CHANGED);
    Some(())
}

struct Plate;

#[mod_api::horizon_part]
impl BlockPart for Plate {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click);
        // A stranger's click does nothing, but is still taken.
        Some(InteractionResult::Success)
    }

    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if !level.is_client_side() && level.state_property(event.state, POWERED) == Some("false") {
            queue(&place(event.dimension, event.pos), false);
        }
    }

    /// Asks for the first check of a plate that is now pressed, also of one put back or set by a command.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let pressed = |state: BlockState| {
            state.block() == event.state.block()
                && level.state_property(state, POWERED) == Some("true")
        };
        let place = place(event.dimension.key().id(), event.pos);
        match (pressed(event.old), pressed(event.state)) {
            (false, true) => {
                if let Some(now) = level.game_time() {
                    since().insert(place.clone(), now);
                }
                level.schedule_block_tick(place.1, event.state.block(), CHECK_TICKS);
            }
            (true, false) => {
                since().remove(&place);
            }
            _ => {}
        }
        Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        if level.state_property(event.state, POWERED) != Some("true") {
            return Flow::Continue;
        }
        let place = place(event.dimension.key().id(), event.pos);
        let since = since().get(&place).copied();
        let left = level.game_time().map_or(0, |now| wait(since, now));
        let next = if left > 0 { left } else { CHECK_TICKS };
        level.schedule_block_tick(place.1, event.state.block(), next);
        if left == 0 {
            queue(&place, true);
        }
        Flow::Continue
    }

    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        if level.state_property(event.state, POWERED) == Some("true") {
            let place = place(event.dimension.key().id(), event.pos);
            since().remove(&place);
            held::lock(&GONE).push(&place.0, place.1, event.state);
        }
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pressed = level.state_property(event.state, POWERED) == Some("true");
        event.signal = signal(pressed, event.direct, event.face == Direction::Down);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&DUE, || true);
    }

    #[test]
    fn a_plate_that_is_gone_waits_for_the_part_that_held_it() {
        held::tests::each_part_works_its_own(&GONE, || {
            let block = mod_api::__private::parts_installation::block_key(0);
            BlockStateRecord::new(block, 0).into()
        });
    }
}
