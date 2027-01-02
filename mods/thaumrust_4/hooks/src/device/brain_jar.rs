use crate::{essentia, stack};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::trees::Dice;

const BLOCK: &str = "thaumrust_4:brain_in_a_jar";
const KEY: &str = "brain";
const CAP: i32 = 1000;
const DESPAWN_AGE: u32 = 6000;
const PAYOUT_MAX: i32 = 64;
const ITEM_XP: &str = "xp";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Brain {
    xp: i32,
}

pub struct BrainPart;

#[mod_api::horizon_part]
impl BlockPart for BrainPart {
    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        if let Some(brain) = machine::get::<Brain>(&nbt, KEY) {
            event.output = brain.xp * 15 / CAP;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BrainPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(event.pos) != BLOCK {
            return;
        }
        let mut brain: Brain = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        pull(&mut game, event.pos, &mut brain);
        machine::put(&mut event.entity.nbt, KEY, &brain);
    }
}

fn edit<R>(game: &mut Game<'_>, pos: [i32; 3], f: impl FnOnce(&mut Brain) -> R) -> Option<R> {
    game.native_with_mod_block_entity(pos, |other| {
        let mut brain: Brain = machine::get(&other.nbt, KEY).unwrap_or_default();
        let out = f(&mut brain);
        machine::put(&mut other.nbt, KEY, &brain);
        out
    })
}

fn stored(game: &mut Game<'_>, pos: [i32; 3]) -> i32 {
    edit(game, pos, |b| b.xp).unwrap_or(0)
}

fn pull(game: &mut Game<'_>, pos: [i32; 3], brain: &mut Brain) {
    let dimension = game.host.dimension();
    let min = pos.map(f64::from);
    let max = pos.map(|v| f64::from(v) + 1.0);
    let orbs = game.host.experience_orbs(dimension, min, max);
    for orb in orbs {
        let room = CAP - brain.xp;
        if room <= 0 || orb.value <= 0 {
            break;
        }
        let take = orb.value.min(room);
        brain.xp += take;
        if take == orb.value {
            game.host
                .set_experience_orb(dimension, orb.id, Some(0), None, Some(DESPAWN_AGE));
        } else {
            game.host
                .set_experience_orb(dimension, orb.id, Some(orb.value - take), None, None);
        }
    }
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos) != BLOCK || game.held().is_some() {
        return;
    }
    let xp = stored(&mut game, pos);
    if xp <= 0 {
        return;
    }
    let mut mix = essentia::seed(pos, game.game_time());
    let payout = (mix.below((xp + 1).min(PAYOUT_MAX) as u32) as i32).min(xp);
    if payout <= 0 {
        return;
    }
    edit(&mut game, pos, |b| b.xp -= payout);
    spawn_orb(&mut game, pos, payout);
    essentia::cancel(event);
}

fn spawn_orb(game: &mut Game<'_>, pos: [i32; 3], value: i32) {
    let dimension = game.host.dimension();
    let at = pos.map(|v| f64::from(v) + 0.5);
    if let Some(id) = game.host.summon(
        dimension,
        "minecraft:experience_orb",
        at,
        Default::default(),
    ) {
        game.host
            .set_experience_orb(dimension, id, Some(value), Some(1), None);
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) -> bool {
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.native_block(pos) != BLOCK {
        return false;
    }
    let xp = edit(&mut game, pos, |b| std::mem::take(&mut b.xp)).unwrap_or(0);
    if xp <= 0 {
        return false;
    }
    game.set_block(pos, "minecraft:air");
    let Some(key) = game.key(BLOCK) else {
        return true;
    };
    let Some(mut item) = ItemStack::new(key, 1) else {
        return true;
    };
    stack::write(&mut item, ITEM_XP, &xp);
    let out = game.stack(&item);
    game.pop_resource(pos, out);
    true
}

pub struct BrainItem;

#[mod_api::horizon_part]
impl ItemPart for BrainItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(xp) = stack::read::<i32>(event.stack, ITEM_XP) else {
            return;
        };
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != BLOCK {
            return;
        }
        game.native_with_mod_block_entity(pos, |e| machine::put(&mut e.nbt, KEY, &Brain { xp }));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("brain_in_a_jar")
        .blocks(&["brain_in_a_jar"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, BrainPart) {
        log::error!("thaumrust_4 brain in a jar: {error:?}");
    }
    let item = r.item_key("thaumrust_4:brain_in_a_jar");
    r.item_part(item, BrainItem);
}
