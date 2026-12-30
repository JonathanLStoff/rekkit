//! The arcane door in the world: hanging it, clicks, and the plates beside it. Its owner, keys, breaking, coming
//! back and the wand are in [`warding`].
//!
//! The template is the iron door, which opens on redstone. It does so only when its `powered` differs from the
//! signal, so the door writes the signal there itself, first and without opening.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::glue::blocks::held::{self, Queue};
use crate::glue::blocks::warding;
use mod_api::*;
use rekkit_hooks::Game;
use tc::arcane_door::{
    BLOCK, REFUSAL, REFUSED, Side, clicked, drops, facing, hinge, left_of, plates_want, sound,
};
use tc::warding::{PLATE, Ward};

const HALF: &str = "half";
const OPEN: &str = "open";
const POWERED: &str = "powered";

/// The halves a plate's change reached, by dimension: the hook that hears of it cannot read the owners, so the end
/// of the level's tick acts.
static DUE: Mutex<Queue<()>> = Mutex::new(Queue::new());

/// Whether wards are enforced as of the last tick, for the hook on drops, which cannot reach the config.
static ENFORCED: AtomicBool = AtomicBool::new(true);

/// The door's item, for the same hook, which cannot look it up. Every registration sets it anew.
static ITEM: Mutex<Option<ItemKey>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let plate = r.block_key(PLATE);
    let item = r.item_key(BLOCK);
    r.block_part(block, Door { plate });
    *ITEM.lock().unwrap_or_else(PoisonError::into_inner) = Some(item);
}

pub fn stopped() {
    held::lock(&DUE).clear();
    ENFORCED.store(true, Ordering::Relaxed);
}

/// `level_tick_post` on a server, after the plates' own.
pub fn tick(host: &mut dyn ServerHost) {
    ENFORCED.store(warding::enforced(host), Ordering::Relaxed);
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let halves = held::take(host, level, &DUE);
    let mut game = Game::at(host, level);
    for (pos, ()) in halves {
        obey_plates(&mut game, pos);
    }
}

/// `block_drops`: a door drops itself while wards are not enforced (`BlockArcaneDoor#idDropped`).
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(BLOCK) {
        return;
    }
    let half = level.state_property(event.state, HALF);
    if !drops(half, ENFORCED.load(Ordering::Relaxed)) {
        return;
    }
    let item = *ITEM.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(stack) = item.and_then(|item| ItemStack::new(item, 1)) else {
        return;
    };
    let BlockPos { x, y, z } = event.pos;
    let at = [x, y, z].map(|v| f64::from(v) + 0.5);
    event
        .drops
        .push(ItemDrop::new(stack, at, [0.0, 0.2, 0.0], 10));
}

fn is_open(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block_property(pos, OPEN).as_deref() == Some("true")
}

/// Moves both halves of the door that has one at `pos`.
fn set_open(game: &mut Game, [x, y, z]: [i32; 3], open: bool) {
    let upper = game.native_block_property([x, y, z], HALF).as_deref() == Some("upper");
    let lower = if upper { y - 1 } else { y };
    let value = if open { "true" } else { "false" };
    for pos in [[x, lower, z], [x, lower + 1, z]] {
        if game.native_block(pos) == BLOCK {
            game.native_set_block_property(pos, OPEN, value);
        }
    }
    let draws = game
        .level
        .with_random(game.host, |random| [(); 2].map(|()| random.next_float()));
    let [which, pitch] = draws.unwrap_or_default();
    let (sound, pitch) = sound(which, pitch);
    let at = [x, y, z].map(|v| f64::from(v) + 0.5);
    let source = SoundSource::Blocks;
    game.level
        .play_sound(game.host, sound, at, source, 1.0, pitch);
}

fn obey_plates(game: &mut Game, pos: [i32; 3]) {
    if game.native_block(pos) != BLOCK {
        return;
    }
    let host: &dyn Host = &*game.host;
    let Some(door) = warding::ward(host, game.level, pos) else {
        return;
    };
    let [x, y, z] = pos;
    let beside = [[x, y, z - 1], [x, y, z + 1], [x - 1, y, z], [x + 1, y, z]];
    let plates: Vec<(Ward, bool)> = beside
        .into_iter()
        .filter(|&at| game.native_block(at) == PLATE)
        .filter_map(|at| {
            let pressed = game.native_block_property(at, POWERED).as_deref() == Some("true");
            Some((warding::ward(host, game.level, at)?, pressed))
        })
        .collect();
    let want = plates_want(&door, plates.iter().map(|(ward, pressed)| (ward, *pressed)));
    if let Some(open) = want.filter(|open| *open != is_open(game, pos)) {
        set_open(game, pos, open);
    }
}

fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    let player = host.player(click.player)?;
    let user = warding::person(host, player);
    let ward = warding::ward(host, level, click.pos)?;
    let mut game = Game::at(host, level);
    if let Some(open) = clicked(&ward, &user, is_open(&game, click.pos)) {
        set_open(&mut game, click.pos, open);
        return Some(());
    }
    if let Err(error) = player.tell(game.host, Text::literal(REFUSAL)) {
        log::error!("a door's refusal was not told: {error:?}");
    }
    let (sound, volume, pitch) = REFUSED;
    let at = click.pos.map(f64::from);
    level.play_sound(game.host, sound, at, SoundSource::Blocks, volume, pitch);
    Some(())
}

/// How the door hangs at `event.context.pos`. None: not there (`ItemArcaneDoor`, `canPlaceBlockAt`).
fn hang(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<BlockState> {
    if event.context.face != Direction::Up {
        return None;
    }
    let states = level.block_states();
    let BlockPos { x, y, z } = event.context.pos;
    let above = [x, y + 1, z];
    let stands = level.face_sturdy([x, y - 1, z], BlockFace::Up, SupportType::Full);
    let free = level.is_loaded(above)
        && y + 1 < level.min_y() + level.height()
        && states.replaceable(level.block_state(above)?) == Some(true);
    if stands != Some(true) || !free {
        return None;
    }
    let side = |[dx, _, dz]: [i32; 3]| {
        let mut side = Side::default();
        for y in [y, y + 1] {
            let Some(state) = level.block_state([x + dx, y, z + dz]) else {
                continue;
            };
            side.solid += u8::from(states.is_redstone_conductor(state) == Some(true));
            side.door |= state.block() == event.state.block();
        }
        side
    };
    let facing = facing(event.context.yaw);
    let left = left_of(facing);
    let hinge = hinge(side(left), side(left.map(|step| -step)));
    let name =
        format!("{BLOCK}[facing={facing},half=lower,hinge={hinge},open=false,powered=false]");
    level.block_state_id(&name)
}

struct Door {
    plate: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Door {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(hang(level, event))
    }

    /// Once hung it needs nothing below; [`hang`] asks for that.
    fn can_survive(&self, _: &dyn LevelHost, _: &mut CanSurviveEvent) -> Option<bool> {
        Some(true)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        if event.changed == self.plate {
            held::lock(&DUE).push_new(event.dimension.key().id(), pos, ());
        }
        // The state may have changed since the update was sent.
        let Some(state) = level.block_state(pos) else {
            return;
        };
        if state.block() != event.state.block() {
            return;
        }
        let upper = level.state_property(state, HALF) == Some("upper");
        let other = [x, if upper { y - 1 } else { y + 1 }, z];
        let signal = level.has_neighbor_signal(pos) || level.has_neighbor_signal(other);
        let value = if signal { "true" } else { "false" };
        if level.state_property(state, POWERED) != Some(value) {
            let flags = BlockUpdateFlags::CLIENTS.bits();
            level.set_block_property(pos, POWERED, value, flags);
        }
    }

    fn piston_push_reaction(&self, _: &mut PistonPushReactionEvent) -> Option<PushReaction> {
        Some(PushReaction::Immoveable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&DUE, || ());
    }
}
