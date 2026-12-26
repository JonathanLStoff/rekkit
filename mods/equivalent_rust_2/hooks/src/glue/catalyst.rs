//! The destruction catalyst: a right click on a block, or the release key, breaks a cube of blocks in
//! one direction, as the original's loops do. Each block costs fuel; the drops are gathered into one
//! pile and fall at the end.

use std::collections::HashMap;

use super::bags::drop_ball;
use super::charged::{self, Held, Tool};
use super::kit;
use super::nova::gather;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};

const ITEM: &str = "equivalent_rust_2:destruction_catalyst";
/// The stack's own key: the game tick it can be used again at.
const READY_KEY: &str = "destruction_ready_at";
/// The ticks between two uses.
const COOLDOWN: i64 = 5;
const AIR: &str = "minecraft:air";
const SLOTS: usize = 64;

/// The direction of a release, from the look.
#[derive(Clone, Copy)]
enum Aim {
    Down,
    Up,
    PosZ,
    NegX,
    NegZ,
    PosX,
}

pub struct Destruction;

impl Tool for Destruction {
    /// The release key: the sweep from the player's own block along the look.
    fn release(&self, game: &mut Game, held: &mut Held) {
        let now = game.game_time();
        let Some(stack) = slot_stack(game, held.slot) else {
            return;
        };
        if ready_at(&stack) > now || feet_sweep(game, held).is_none() {
            return;
        }
        edit_slot(game, held.slot, |stack| start(stack, now));
    }
}

/// The sweep from the player's feet along the look (`doBreak2`): the release key, and the catalytic
/// lens's right click in air.
pub(super) fn feet_sweep(game: &mut Game, held: &mut Held) -> Option<()> {
    let [yaw, pitch] = game.look()?;
    let (feet, eye) = (game.feet()?, eye_of(game)?);
    kit::sound(game, feet, "destruct", 0.5, 1.0);
    let origin = [feet[0] as i32, eye[1] as i32, feet[2] as i32];
    let aim = aim_of(f64::from(yaw), f64::from(pitch));
    let side = i32::from(held.state.charge) + 1;
    let cells = release_cells(origin, aim, side * side);
    let mut pile = vec![None; SLOTS];
    run(game, &mut held.state.fuel_remaining, &cells, &mut pile);
    drop_ball(game, feet.map(|c| c.floor() as i32), pile);
    Some(())
}

/// The catalytic lens's right click in air (`ItemHyperCatalyst.a`): the sweep from the player.
pub(super) fn air_use(host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if event.hand != Hand::Main {
        return None;
    }
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let now = game.game_time();
    if ready_at(event.stack) > now {
        return None;
    }
    let mut held = charged::state_of(&game, event.stack)?;
    feet_sweep(&mut game, &mut held)?;
    let mut out = event.stack.clone();
    start(&mut out, now);
    charged::save(&game, &mut out, &held);
    let shown = game.stack(&out);
    game.set_held(&shown);
    Some(InteractionResult::Success)
}

pub(super) struct Use;

#[mod_api::horizon_part]
impl ItemPart for Use {
    /// The right click on a block: the sweep from the clicked block, into the block.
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
        if ready_at(event.stack) > now {
            return None;
        }
        let mut held = charged::state_of(&game, event.stack)?;
        let side = i32::from(held.state.charge) + 1;
        let cells = click_cells(event.pos, side_of(event.face), side * side);
        let mut pile = vec![None; SLOTS];
        run(&mut game, &mut held.state.fuel_remaining, &cells, &mut pile);
        kit::sound(&mut game, event.pos.map(f64::from), "destruct", 0.5, 1.0);
        let mut out = event.stack.clone();
        start(&mut out, now);
        charged::save(&game, &mut out, &held);
        let shown = game.stack(&out);
        game.set_held(&shown);
        drop_ball(&mut game, event.pos, pile);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ITEM);
    r.item_part(item, Use);
}

/// The loop both uses share: an empty fuel is refilled before each block, then a fuelled block breaks.
fn run(game: &mut Game, fuel: &mut i32, cells: &[[i32; 3]], pile: &mut [Option<Stack>]) {
    for &cell in cells {
        if *fuel < 1 {
            charged::consume_reagent(game, fuel);
        }
        if *fuel > 0 {
            break_block(game, fuel, cell, pile);
        }
    }
}

/// `breakBlock`: a block of hardness 0 to 10 gives its drops to the pile, costs one fuel and goes to air.
fn break_block(game: &mut Game, fuel: &mut i32, pos: [i32; 3], pile: &mut [Option<Stack>]) {
    if game.native_block(pos) == AIR {
        return;
    }
    let Some(hardness) = hardness(game, pos) else {
        return;
    };
    if !(0.0..=10.0).contains(&hardness) {
        return;
    }
    let drops = game.block_drops(pos);
    gather(game, pile, drops);
    *fuel -= 1;
    game.set_block(pos, AIR);
}

fn hardness(game: &Game, pos: [i32; 3]) -> Option<f32> {
    let host = &*game.host;
    let state = game.level.block_state(host, pos)?;
    host.block_states().destroy_speed(state)
}

/// The cells of one sweep: each depth along `axis` (0 x, 1 y, 2 z) in order, and a 3x3 box across
/// the other two axes.
fn sweep(origin: [i32; 3], axis: usize, depths: impl IntoIterator<Item = i32>) -> Vec<[i32; 3]> {
    let (outer, inner) = match axis {
        0 => (2, 1),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut cells = Vec::new();
    for depth in depths {
        for u in -1..=1 {
            for v in -1..=1 {
                let mut cell = origin;
                cell[axis] += depth;
                cell[outer] += u;
                cell[inner] += v;
                cells.push(cell);
            }
        }
    }
    cells
}

/// The right click's sweep: the depth runs into the block from the clicked face. `side` is the
/// Minecraft side index of the clicked face.
fn click_cells(pos: [i32; 3], side: usize, size: i32) -> Vec<[i32; 3]> {
    match side {
        0 => sweep(pos, 1, (-(size - 1)..=0).rev()),
        1 => sweep(pos, 1, 0..=size - 1),
        2 => sweep(pos, 2, 0..=size - 1),
        3 => sweep(pos, 2, (-(size - 1)..=0).rev()),
        4 => sweep(pos, 0, 0..=size - 1),
        _ => sweep(pos, 0, (-(size - 1)..=0).rev()),
    }
}

/// The release's sweep, which starts two blocks out up and down and one out to the sides.
fn release_cells(origin: [i32; 3], aim: Aim, size: i32) -> Vec<[i32; 3]> {
    match aim {
        Aim::Down => sweep(origin, 1, (-(size + 1)..=-2).rev()),
        Aim::Up => sweep(origin, 1, 2..=size + 1),
        Aim::PosZ => sweep(origin, 2, 1..=size),
        Aim::NegX => sweep(origin, 0, (-size..=-1).rev()),
        Aim::NegZ => sweep(origin, 2, (-size..=-1).rev()),
        Aim::PosX => sweep(origin, 0, 1..=size),
    }
}

/// `EEBase.direction`: a steep pitch aims up or down, else the nearest horizontal side.
fn aim_of(yaw: f64, pitch: f64) -> Aim {
    if pitch <= -55.0 {
        return Aim::Up;
    }
    if pitch >= 55.0 {
        return Aim::Down;
    }
    match ((yaw * 4.0 / 360.0 + 0.5).floor() as i32).rem_euclid(4) + 2 {
        2 => Aim::PosZ,
        3 => Aim::NegX,
        4 => Aim::NegZ,
        _ => Aim::PosX,
    }
}

/// The Minecraft side index of a clicked face: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east.
pub(super) fn side_of(face: [i32; 3]) -> usize {
    match face {
        [0, -1, 0] => 0,
        [0, 0, -1] => 2,
        [0, 0, 1] => 3,
        [-1, 0, 0] => 4,
        [1, 0, 0] => 5,
        _ => 1,
    }
}

/// The player's eye position, which the release's sweep starts from.
fn eye_of(game: &mut Game) -> Option<[f64; 3]> {
    let uuid = game.player()?;
    let player = game.host.player(uuid)?;
    player.entity().eye_position(&*game.host)
}

fn ready_at(stack: &ItemStack) -> i64 {
    bridge::custom_data(stack)
        .get(READY_KEY)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

/// Starts the cooldown on the stack.
fn start(stack: &mut ItemStack, now: i64) {
    let ready = (now + COOLDOWN).to_string();
    bridge::set_custom_data(
        stack,
        &HashMap::from([(READY_KEY.to_string(), ready)]),
        None,
    );
}

fn slot_stack(game: &mut Game, slot: usize) -> Option<ItemStack> {
    game.slot(slot).and_then(|now| game.engine(&now))
}

/// Edits the stack in `slot` and writes it back.
fn edit_slot(game: &mut Game, slot: usize, edit: impl FnOnce(&mut ItemStack)) {
    let Some(mut stack) = slot_stack(game, slot) else {
        return;
    };
    edit(&mut stack);
    let copy = game.stack(&stack);
    game.set_slot(slot, Some(&copy));
}
