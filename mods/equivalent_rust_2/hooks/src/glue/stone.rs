//! The philosopher's stone: the right click on a block or the air, the toggle that cycles the transmute
//! mode, and the extra key's portable crafting window. The mode and the cooldown live in the stack's own
//! custom-data key, written only when the stone is used or toggled, so the held swing never restarts per tick.
//! The release key throws the essence that turns a mob into another.

use std::collections::HashMap;

use super::charged::{Held, Tool};
use super::kit;
use super::projectile::{self, Shot};
use super::rings;
use ee2::charge::Charged;
use ee2::stone::{self, Liquid, Mode};
use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::{Game, bridge};
use serde::{Deserialize, Serialize};

const KEY: &str = "philosopher_stone";
const ITEM: &str = "equivalent_rust_2:philosophers_stone";
const CRAFTING: &str = "minecraft:crafting";
/// The block states a transmutation keeps: a log's axis, a leaf's persistent and distance.
const KEPT: [&str; 3] = ["axis", "persistent", "distance"];

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ITEM);
    r.item_part(item, Stone);
}

struct Stone;

/// The stone's tool: the toggle cycles the mode, the extra key opens the crafting window.
pub struct StoneTool;

/// What the stone saves on its stack: the transmute mode and the tick its cooldown ends at.
#[derive(Default, Serialize, Deserialize)]
struct StoneState {
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    ready_at: i64,
}

/// The side a clicked face is: the face normal, north when it is none of the six.
fn side_of(face: [i32; 3]) -> Direction {
    match face {
        [0, -1, 0] => Direction::Down,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        [1, 0, 0] => Direction::East,
        _ => Direction::Up,
    }
}

/// The charge level the stack's saved state holds; 0 for a stack without one.
fn charge_of(stack: &ItemStack) -> u8 {
    bridge::custom_data(stack)
        .get("charged")
        .and_then(|json| ::serde_json::from_str::<Charged>(json).ok())
        .map_or(0, |state| state.charge)
}

fn state_of(stack: &ItemStack) -> StoneState {
    bridge::custom_data(stack)
        .get(KEY)
        .and_then(|json| ::serde_json::from_str(json).ok())
        .unwrap_or_default()
}

fn save_state(stack: &mut ItemStack, state: &StoneState) {
    let Ok(json) = ::serde_json::to_string(state) else {
        return;
    };
    bridge::set_custom_data(stack, &HashMap::from([(KEY.to_string(), json)]), None);
}

/// The ticks left on the cooldown at `now`, never negative.
fn cooling(state: &StoneState, now: i64) -> i32 {
    let left = state
        .ready_at
        .saturating_sub(now)
        .clamp(0, i64::from(i32::MAX));
    i32::try_from(left).unwrap_or(0)
}

/// Starts the cooldown; the block click and the air click share it.
fn start(state: &mut StoneState, now: i64) {
    state.ready_at = now + i64::from(stone::COOLDOWN_TICKS);
}

/// Puts the stack back in the main hand with its saved state written.
fn write_held(game: &mut Game, stack: &ItemStack, state: &StoneState) {
    let mut next = stack.clone();
    save_state(&mut next, state);
    let copy = game.stack(&next);
    game.set_held(&copy);
}

/// Edits the stack in `slot` and writes it back.
fn edit_slot(game: &mut Game, slot: usize, edit: impl FnOnce(&mut ItemStack)) {
    let Some(mut stack) = game.slot(slot).and_then(|now| game.engine(&now)) else {
        return;
    };
    edit(&mut stack);
    let copy = game.stack(&stack);
    game.set_slot(slot, Some(&copy));
}

/// Whether the acting player may change `pos`: `ServerLevel.mayInteract` (spawn protection and the
/// world border) and `Player.mayBuild` (adventure mode). Claims are not in the engine's check.
fn may_change(game: &Game, pos: [i32; 3]) -> bool {
    let Some(player) = game.player().and_then(|id| game.host.player(id)) else {
        return false;
    };
    player.may_interact(&*game.host, pos).unwrap_or(false)
        && player.may_build(&*game.host).unwrap_or(false)
}

/// Sets `pos` to `next` and keeps the block states a transmutation keeps. True when the block changed.
fn replace(game: &mut Game, pos: [i32; 3], next: &str) -> bool {
    let kept: Vec<(&str, String)> = KEPT
        .iter()
        .filter_map(|&key| {
            game.native_block_property(pos, key)
                .map(|value| (key, value))
        })
        .collect();
    let set = game.set_block(pos, next);
    for (key, value) in kept {
        game.native_set_block_property(pos, key, &value);
    }
    set
}

/// The extra change beside a transmuted block, one block above or below it.
fn neighbour(game: &mut Game, cell: [i32; 3], change: stone::Neighbour) {
    let dy = match change.spot {
        stone::Spot::Above => 1,
        stone::Spot::Below => -1,
    };
    let pos = [cell[0], cell[1] + dy, cell[2]];
    if !may_change(game, pos) {
        return;
    }
    if change.when.is_empty() || game.native_block(pos) == change.when {
        game.set_block(pos, change.to);
    }
}

fn liquid_of(id: &str) -> Option<Liquid> {
    match id {
        "minecraft:water" => Some(Liquid::Water),
        "minecraft:lava" => Some(Liquid::Lava),
        _ => None,
    }
}

/// The lava level: 0 for a source block, which is the only one the air click changes.
fn level_of(game: &Game, pos: [i32; 3]) -> u8 {
    game.native_block_property(pos, "level")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

/// The chat line the toggle answers with, the original's wording per mode.
fn mode_line(mode: Mode) -> &'static str {
    match mode {
        Mode::Cube => "Philosopher Stone transmuting in a cube.",
        Mode::Line => "Philosopher Stone transmuting in a line.",
        Mode::Panel => "Philosopher Stone transmuting in a panel.",
    }
}

impl Tool for StoneTool {
    fn toggle(&self, game: &mut Game, held: &mut Held) {
        let mut mode = Mode::default();
        edit_slot(game, held.slot, |stack| {
            let mut state = state_of(stack);
            state.mode = state.mode.next();
            mode = state.mode;
            save_state(stack, &state);
        });
        game.native_chat(mode_line(mode));
    }

    fn release(&self, game: &mut Game, held: &mut Held) {
        let charge = held.state.charge;
        rings::sfx(game, "transmute", 0.6, 1.0);
        projectile::launch(game, Shot::Essence { charge });
    }

    /// Opens the portable crafting window; the stone in hand keeps it open.
    fn extra(&self, game: &mut Game, _held: &mut Held) {
        let Some(uuid) = game.player() else {
            return;
        };
        let keep: Vec<_> = game.key(ITEM).into_iter().collect();
        let host = &mut *game.host;
        let Some(player) = host.player(uuid) else {
            return;
        };
        let Some(menu) = host
            .menu_keys()
            .into_iter()
            .find(|key| key.id(host) == CRAFTING)
        else {
            return;
        };
        if let Err(error) = player.open_station(host, menu, Vec::new(), keep) {
            log::error!("the stone's crafting window did not open: {error:?}");
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Stone {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let now = game.game_time();
        let mut state = state_of(event.stack);
        if !stone::ready(cooling(&state, now)) {
            return None;
        }
        start(&mut state, now);
        let side = side_of(event.face);
        let center = stone::snow_target(&game.native_block(event.pos), side, event.pos);
        let origin = game.native_block(center);
        let cells = if stone::is_tree(&origin) {
            vec![center]
        } else {
            stone::area(center, side, charge_of(event.stack), state.mode)
        };
        let sneaking = game.is_sneaking();
        let nether = game.level.dimension() == DimensionKey::NETHER;
        let mut changed = false;
        for cell in cells {
            if !may_change(&game, cell) {
                continue;
            }
            let block = game.native_block(cell);
            let above = game.native_block([cell[0], cell[1] + 1, cell[2]]);
            let next = if stone::is_tree(&origin) {
                stone::tree(&block)
            } else if stone::in_area(&origin, &block) {
                stone::transmute(&block, sneaking, nether, &above)
            } else {
                None
            };
            if let Some(next) = next {
                changed |= replace(&mut game, cell, next);
                if let Some(change) = stone::neighbour(&block, sneaking) {
                    neighbour(&mut game, cell, change);
                }
            }
        }
        write_held(&mut game, event.stack, &state);
        if !changed {
            return None;
        }
        kit::sound(&mut game, center.map(f64::from), "transmute", 0.6, 1.0);
        Some(InteractionResult::Success)
    }

    /// The air click: a ray of five blocks onto water or lava, which the cube of the charge turns.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let now = game.game_time();
        let mut state = state_of(event.stack);
        if !stone::ready(cooling(&state, now)) {
            return None;
        }
        let entity = game.host.player(event.player)?.entity();
        let hit = entity.pick_with_fluids(&*game.host, 5.0, true)?;
        if hit.miss {
            return None;
        }
        let liquid = liquid_of(&game.native_block(hit.block))?;
        let mut changed = false;
        for cell in stone::air_cube(hit.block, charge_of(event.stack)) {
            if liquid_of(&game.native_block(cell)) != Some(liquid) || !may_change(&game, cell) {
                continue;
            }
            let meta = level_of(&game, cell);
            let above = game.native_block([cell[0], cell[1] + 1, cell[2]]);
            if let Some(next) = stone::air_click(liquid, meta, &above) {
                changed |= game.set_block(cell, next);
            }
        }
        start(&mut state, now);
        write_held(&mut game, event.stack, &state);
        if !changed {
            return None;
        }
        kit::sound(&mut game, hit.block.map(f64::from), "transmute", 0.6, 1.0);
        Some(InteractionResult::Success)
    }
}
