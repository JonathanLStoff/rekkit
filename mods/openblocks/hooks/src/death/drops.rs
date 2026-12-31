//! A dead player's things go into a grave (`PlayerDeathHandler`).
//!
//! The drops are taken when they are about to fall, and the grave is placed when the level has
//! ticked: what killed the player may still blow up the place.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config;
use ox::death::draw::day;
use ox::death::grave::SLOTS;
use ox::death::plan::{Death, Load, plan};
use ox::death::search::{Area, Cell, Ground, find};
use ox::death::store::Kind;
use rekkit_hooks::game::Game;

use super::cause;
use super::grave::{GRAVE, inscribe};
use super::message;
use super::store::{self, Dump, place};
use crate::base::game_rules;

const KEEP_INVENTORY: &str = "minecraft:keep_inventory";
const AIR: &str = "minecraft:air";
const DIRT: &str = "minecraft:dirt";

/// One who died and has no grave yet.
struct Dead {
    level: LevelRef,
    player: u128,
    name: String,
    at: [f64; 3],
    /// What the grave says, as it saves it.
    message: String,
    load: Load<ItemDrop>,
}

static DEAD: Mutex<Vec<Dead>> = Mutex::new(Vec::new());
/// What the game itself says of those who are dying.
static CAUSES: Mutex<Option<HashMap<u128, Text>>> = Mutex::new(None);

fn dead() -> MutexGuard<'static, Vec<Dead>> {
    DEAD.lock().unwrap_or_else(PoisonError::into_inner)
}

fn with_causes<T>(act: impl FnOnce(&mut HashMap<u128, Text>) -> T) -> T {
    let mut causes = CAUSES.lock().unwrap_or_else(PoisonError::into_inner);
    act(causes.get_or_insert_default())
}

/// Asked of every death, before the message: only of `/kill` does the game name the cause here, and
/// the last blow would be another one then.
pub fn player_died(host: &dyn ServerHost, event: &PlayerDiedEvent<'_>) {
    let name = host.player(event.player).and_then(|it| it.name(host));
    let named = event.cause.zip(name);
    with_causes(|causes| match named {
        Some((cause, name)) => {
            let words = Text::translate(cause, vec![Text::literal(name)]);
            causes.insert(event.player, words)
        }
        None => causes.remove(&event.player),
    });
}

pub fn player_death_message(event: &PlayerDeathMessageEvent<'_>) {
    let player = event.player.uuid();
    with_causes(|causes| match event.message.clone() {
        Some(message) => causes.insert(player, message),
        None => causes.remove(&player),
    });
}

/// The last of the mod's to see the drops, for they may be more by then.
pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Option<()> {
    let uuid = event.player?;
    let cause = with_causes(|causes| causes.remove(&uuid));
    let settings = config::settings();
    if !settings.switches.has(GRAVE) {
        log::debug!("graves are switched off, none for {uuid:032x}");
        return None;
    }
    let player = host.player(uuid)?;
    let level = player.level(&*host)?;
    let at = player.entity().position(&*host)?;
    let keeps = host.game_rule(KEEP_INVENTORY);
    let death = Death {
        is_fake: player.is_fake(&*host) == Some(true),
        cancelled: event.cancelled,
        keep_inventory: matches!(keeps, Ok(GameRuleValue::Bool(true))),
        spawn_graves: game_rules::spawn_graves(&*host),
        needs_grave: settings.graves.requires_grave_in_inv,
        is_creative: player.is_creative(&*host) == Some(true),
    };
    let load = match plan(death, event.drops, |drop| take_grave(&*host, drop)) {
        Ok(load) => load,
        Err(why) => {
            log::debug!("no grave for {uuid:032x}: {why:?}");
            return None;
        }
    };
    let name = player.name(&*host).unwrap_or_default();
    // The game has no words while the chat is to say nothing of deaths.
    let cause = cause.unwrap_or_else(|| {
        let name = Text::literal(name.clone());
        cause::words(&*host, player.entity(), name, event.source)
    });
    let ticks = level.game_time(&*host).unwrap_or(0);
    let mut when = Text::literal(day(ticks));
    when.style.color = Some("white".into());
    when.style.bold = Some(true);
    let message = Text::translate("openblocks.misc.grave_msg", vec![cause, when]);
    dead().push(Dead {
        level,
        player: uuid,
        name,
        at,
        message: message::to_json(&message),
        load,
    });
    None
}

/// One grave item off a drop, and what is left of the drop.
fn take_grave(host: &dyn ServerHost, drop: &ItemDrop) -> Option<(ItemDrop, Option<ItemDrop>)> {
    if drop.stack.item().id(host) != GRAVE {
        return None;
    }
    let with = |stack| {
        let mut other = drop.clone();
        other.stack = stack;
        other
    };
    let parts = drop.stack.clone().split(1);
    Some((with(parts.taken?), parts.remainder.map(with)))
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = {
        let mut dead = dead();
        if dead.is_empty() {
            return;
        }
        let is_here = |one: &mut Dead| one.level.dimension() == level.dimension();
        dead.extract_if(.., is_here).collect::<Vec<_>>()
    };
    for one in here {
        bury(&mut Game::at(host, level), one);
    }
}

/// Nobody who died in the last tick loses his things with the server.
pub fn server_stopping(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *dead());
    for one in all {
        let level = one.level;
        bury(&mut Game::at(host, level), one);
    }
}

pub fn server_stopped() {
    dead().clear();
    with_causes(HashMap::clear);
}

fn bury(game: &mut Game, one: Dead) {
    let died = one.at.map(|v| v.floor() as i32);
    let settings = config::settings();
    let graves = &settings.graves;
    let (bottom, height) = game.native_world_height();
    let area = Area {
        range: graves.spawn_range,
        destructive: graves.destructive_graves,
        lowest: graves.minimal_pos_y,
        highest: graves.maximal_pos_y,
    }
    .within(bottom, height);
    let player = game.host.player(one.player);
    let near = Near {
        host: &*game.host,
        level: game.level,
        player,
    };
    let found = find(died, area, &near);
    let base = found
        .map(|[x, y, z]| [x, y - 1, z])
        .filter(|&below| graves.can_spawn_base && near.is_air(below));
    if settings.debug.graves_debug {
        log::info!(
            "{} died at {died:?} with {} stacks; the grave: {found:?}, earth under it: {base:?}",
            one.name,
            one.load.loot.len()
        );
    }
    let grave = found.filter(|&at| dig(game, at, base));
    if graves.store_contents {
        store_copy(&*game.host, &one, died, grave);
    }
    let Some(at) = grave else {
        log::info!("no place for the grave of {} near {died:?}", one.name);
        for drop in one.load.all() {
            fall(game, &drop);
        }
        return;
    };
    inscribe(game, at, &one.name, Some(&one.message));
    for (slot, drop) in one.load.loot.iter().enumerate() {
        let stack = Some(drop.stack.clone());
        if slot >= SLOTS || !game.set_item_slot(at, slot as u32, stack) {
            log::warn!("the grave at {at:?} has no room for stack {slot}");
            fall(game, drop);
        }
    }
    log::info!("the grave of {} is at {at:?}", one.name);
}

/// Sets the empty grave. False if there is none then, and what was there is as it was, but for a
/// block that had to go.
fn dig(game: &mut Game, at: Cell, base: Option<Cell>) -> bool {
    if let Some(base) = base {
        game.set_block(base, DIRT);
    }
    let set = game.set_block(at, GRAVE);
    if game.host.block_entity(game.level, at).is_some() && game.native_block(at) == GRAVE {
        return true;
    }
    log::warn!("the grave at {at:?} does not stand");
    if set && game.native_block(at) == GRAVE {
        game.set_block(at, AIR);
    }
    false
}

/// `PlayerDeathHandler.backupGrave`.
fn store_copy(host: &dyn ServerHost, one: &Dead, died: Cell, grave: Option<Cell>) {
    let loot = one.load.loot.iter();
    let mut extras = vec![
        ("PlayerLocation", place(died, Tag::Int)),
        ("Placed", Tag::Byte(grave.is_some().into())),
    ];
    if let Some(at) = grave {
        extras.push(("GraveLocation", place(at, Tag::Int)));
    }
    let dump = Dump {
        kind: Kind::Grave,
        player: &one.name,
        uuid: one.player,
        size: one.load.loot.len(),
        stacks: loot.map(|drop| &drop.stack).enumerate().collect(),
        extras,
    };
    match store::write(host, &dump) {
        Ok((_, path)) => log::info!("Grave backup for player {} saved to {path}", one.name),
        Err(error) => log::warn!(
            "Failed to store grave backup for player {}: {error}",
            one.name
        ),
    }
}

/// As it would have fallen without the mod.
fn fall(game: &mut Game, drop: &ItemDrop) {
    let [x, y, z] = drop.position;
    let stack = drop.stack.clone();
    let level = game.level;
    let (motion, delay) = (drop.velocity, drop.pickup_delay);
    let fallen = level.spawn_item_with_motion(game.host, x, y, z, stack, motion, delay);
    if !matches!(fallen, Ok(Some(_))) {
        log::error!("a stack of a dead player did not start at {x} {y} {z}: {fallen:?}");
    }
}

/// The world around one who died.
struct Near<'a> {
    host: &'a dyn ServerHost,
    level: LevelRef,
    /// None if he is not in the level any more: nothing forbids him anything then.
    player: Option<PlayerRef>,
}

impl Near<'_> {
    fn is_open(&self, cell: Cell) -> bool {
        self.level.is_loaded(self.host, cell)
            && self
                .player
                .and_then(|player| player.may_interact(self.host, cell))
                != Some(false)
    }

    fn is_air(&self, cell: Cell) -> bool {
        let state = self.level.block_state(self.host, cell);
        // That of a cave is another block.
        self.is_open(cell)
            && state.is_some_and(|state| self.host.block_states().is_air(state) == Some(true))
    }
}

impl Ground for Near<'_> {
    fn is_free(&self, cell: Cell) -> bool {
        let state = self.level.block_state(self.host, cell);
        state.is_some_and(|state| self.host.block_states().replaceable(state) == Some(true))
            && self.is_open(cell)
    }

    fn can_be_broken(&self, cell: Cell) -> bool {
        let Some(state) = self.level.block_state(self.host, cell) else {
            return false;
        };
        let states = self.host.block_states();
        states
            .destroy_speed(state)
            .is_some_and(|speed| speed >= 0.0)
            && states.has_block_entity(state) == Some(false)
            && self.is_open(cell)
    }
}
