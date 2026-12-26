//! The ring of arcana: one ring with four modes. Ice and fire are the zero ring's and the ignition ring's steps, wind is
//! Swiftwolf's push and flight, earth is the harvest band's. Its mode, first-seen flag and thunder cooldown are kept in
//! the stack's custom data under `KEY`, beside the charged state.

use std::collections::HashMap;

use mod_api::*;
use rekkit_hooks::{Game, bridge};
use serde::{Deserialize, Serialize};

use super::charged::{self, Held, Tool};
use super::harvest::{self, Smoke};
use super::kit;
use super::projectile::{self, Shot};
use super::rings;

const PREFIX: &str = "equivalent_rust_2:";
const ID: &str = "ring_of_arcana";
const KEY: &str = "arcana";
/// Ticks between two bolts of the thunder.
const THUNDER_COOLDOWN: i32 = 20;
/// The chance per tick and living thing of the interdiction's bolt: 1 in this.
const INTERDICT_ODDS: u32 = 1200;
/// The thunder time the interdiction sets the storm to, in ticks.
const STORM_TIME: i32 = 300;
/// The fire wall's charge, fixed at the original's tempCharge.
const WALL_CHARGE: i32 = 10;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    #[default]
    Ice,
    Fire,
    Wind,
    Earth,
}

impl Mode {
    fn next(self) -> Mode {
        match self {
            Mode::Ice => Mode::Fire,
            Mode::Fire => Mode::Wind,
            Mode::Wind => Mode::Earth,
            Mode::Earth => Mode::Ice,
        }
    }
}

/// The ring's own state, kept beside the charged state.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
struct Saved {
    mode: Mode,
    init: bool,
    thunder: i32,
}

pub struct Arcana;

impl Tool for Arcana {
    /// The inventory tick: a ring seen for the first time moves on one mode, so a new ring starts on fire.
    fn passive(&self, game: &mut Game, held: &mut Held) {
        let mut saved = load(game, held.slot);
        if saved.init {
            return;
        }
        saved.init = true;
        saved.mode = saved.mode.next();
        store(game, held.slot, &saved);
    }

    /// The extra key moves to the next mode, with no sound and no cost.
    fn extra(&self, game: &mut Game, held: &mut Held) {
        let mut saved = load(game, held.slot);
        saved.mode = saved.mode.next();
        store(game, held.slot, &saved);
    }

    fn release(&self, game: &mut Game, held: &mut Held) {
        let mut saved = load(game, held.slot);
        match saved.mode {
            Mode::Ice => {
                rings::sfx(game, "wall", 1.0, 1.0);
                rings::freeze_area(game, 0);
            }
            Mode::Fire => {
                rings::sfx(game, "wall", 1.0, 1.0);
                rings::fire_wall(game, WALL_CHARGE);
            }
            Mode::Wind => {
                if let Some(me) = player_entity(game) {
                    thunder(game, me, &mut saved);
                    store(game, held.slot, &saved);
                }
            }
            Mode::Earth => {
                if let Some(centre) = harvest::centre(game) {
                    harvest::fertilise_around(game, centre, Smoke::Ring);
                }
            }
        }
    }
}

/// The right click in air, by mode: the ice ball, the fire ball, the gale. Earth has none.
struct ArcanaUse;

#[mod_api::horizon_part]
impl ItemPart for ArcanaUse {
    /// The right click on a block plants, as the harvest band does, in any mode; a planted block takes no air use.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        harvest::plant(&mut game, event.pos)
            .then(|| game.answer())
            .flatten()
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        match stack_saved(event.stack).mode {
            Mode::Ice => {
                let pitch = 0.4 / (rings::roll_unit(&mut game) * 0.4 + 0.8);
                if let Some(at) = game.feet() {
                    game.play_sound("minecraft:entity.arrow.shoot", at, 0.5, pitch);
                }
                projectile::launch(&mut game, Shot::Ice);
            }
            Mode::Fire => {
                rings::sfx(&mut game, "wall", 1.0, 1.0);
                projectile::launch(&mut game, Shot::Fire);
            }
            Mode::Wind => {
                rings::sfx(&mut game, "gust", 0.6, 1.0);
                projectile::launch(&mut game, Shot::Wind);
            }
            Mode::Earth => return None,
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(&format!("{PREFIX}{ID}"));
    r.item_part(item, ArcanaUse);
}

/// Whether an item id is the ring of arcana.
pub fn owns(id: &str) -> bool {
    id.strip_prefix(PREFIX) == Some(ID)
}

/// The hotbar's arcana ring, every tick: the fall and thunder steps, the timer and the mode's step while on, and the
/// earth's harvest on or off. True while it gives flight (wind, on); `rings::player_tick` grants or takes that flight
/// together with Swiftwolf's.
pub(super) fn tick(game: &mut Game, me: EntityRef, held: &mut Held) -> bool {
    let mut saved = load(game, held.slot);
    let saved_before = saved;
    let state_before = held.state;
    me.reset_fall_distance(game.host);
    saved.thunder = (saved.thunder - 1).max(0);
    if held.state.active {
        step_on(game, me, held, saved.mode);
    }
    if let Some(centre) = harvest::centre(game).filter(|_| saved.mode == Mode::Earth) {
        rings::clear_fire_below(game, centre);
        harvest::passive_around(game, centre, harvest::REACH, Smoke::Ring);
        if held.state.active {
            harvest::active_around(game, centre, harvest::REACH, Smoke::Ring);
        }
    }
    if saved != saved_before {
        store(game, held.slot, &saved);
    }
    if held.state != state_before {
        rings::commit(game, held.slot, held);
    }
    held.state.active && saved.mode == Mode::Wind
}

/// The timer and the mode's step while the ring is on. The fuel refills from reagent when it runs out and the ring
/// switches off when there is none. Wind burns a second per tick on the interdiction.
fn step_on(game: &mut Game, me: EntityRef, held: &mut Held, mode: Mode) {
    held.state.fuel_remaining -= 1;
    if held.state.fuel_remaining <= 0 {
        charged::consume_reagent(game, &mut held.state.fuel_remaining);
    }
    if held.state.fuel_remaining <= 0 {
        charged::toggle_base(game, held);
        return;
    }
    match mode {
        Mode::Ice => rings::freeze(game, me),
        Mode::Fire => rings::burn(game, me),
        Mode::Wind => {
            interdiction(game, me);
            held.state.fuel_remaining -= 1;
            if held.state.fuel_remaining <= 0 {
                charged::toggle_base(game, held);
            }
        }
        Mode::Earth => {}
    }
}

/// The wind's interdiction: a 1 in 1200 bolt per living thing near the ring, the Swiftwolf push on the same
/// things, and the storm set on while the world has none.
fn interdiction(game: &mut Game, me: EntityRef) {
    for entity in rings::living_near(game, me) {
        if !rings::is_player(game, entity) && kit::roll(game, INTERDICT_ODDS) == 0 {
            strike_on(game, entity);
        }
    }
    rings::push(game, me);
    if game.level.is_thundering(&*game.host) == Some(false) {
        let raining = game.level.is_raining(&*game.host).unwrap_or(false);
        game.level
            .set_weather(game.host, 0, STORM_TIME, raining, true);
    }
}

/// The wind's release: the first living thing near the ring that the sky reaches takes a bolt, and the ring then
/// waits its cooldown.
fn thunder(game: &mut Game, me: EntityRef, saved: &mut Saved) {
    if saved.thunder > 0 {
        return;
    }
    for entity in rings::living_near(game, me) {
        if strike_on(game, entity) {
            saved.thunder = THUNDER_COOLDOWN;
            return;
        }
    }
}

/// A bolt on the entity's position if the sky reaches its cell. True when it struck.
fn strike_on(game: &mut Game, entity: EntityRef) -> bool {
    let Some(at) = entity.position(&*game.host) else {
        return false;
    };
    let cell = at.map(|v| v.floor() as i32);
    if game.level.lightning_target(game.host, cell).is_none() {
        return false;
    }
    game.level.strike_lightning(game.host, at, false);
    true
}

fn player_entity(game: &Game) -> Option<EntityRef> {
    let owner = game.player()?;
    game.host.player(owner).map(|p| p.entity())
}

fn stack_saved(stack: &ItemStack) -> Saved {
    bridge::custom_data(stack)
        .get(KEY)
        .and_then(|json| ::serde_json::from_str(json).ok())
        .unwrap_or_default()
}

fn load(game: &mut Game, slot: usize) -> Saved {
    rings::read(game, slot).map_or_else(Saved::default, |stack| stack_saved(&stack))
}

fn store(game: &mut Game, slot: usize, saved: &Saved) {
    let Some(mut now) = rings::read(game, slot) else {
        return;
    };
    let Ok(json) = ::serde_json::to_string(saved) else {
        return;
    };
    bridge::set_custom_data(&mut now, &HashMap::from([(KEY.to_string(), json)]), None);
    let copy = game.stack(&now);
    game.set_slot(slot, Some(&copy));
}
