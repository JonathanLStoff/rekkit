//! Clicks on a guide: its buttons, dyes, and for the builder guide the block in the hand. The box
//! around the button the crosshair is on stands in for the block's outline.

use mod_api::*;
use ox::base::config::settings;
use ox::guide::block_entity::{Changed, Guide};
use ox::guide::controls::{Act, Corners, button_at};
use rekkit_hooks::game::Game;

use super::block_entity::{BUILDER, GUIDE, read, read_state, turn, write};
use super::builder;
use crate::transport::elevator;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Whether the buttons take this click: a builder guide leaves one with a block to its building
/// (`BlockBuilderGuide#areButtonsActive`).
fn buttons_work(builder: bool, held: Option<&ItemStack>, host: &dyn Host) -> bool {
    !builder || held.is_none_or(|stack| host.item_block(stack.item()).is_none())
}

/// Where in its cell a block was hit.
fn in_cell(point: [f64; 3], pos: [i32; 3]) -> [f64; 3] {
    std::array::from_fn(|i| point[i] - f64::from(pos[i]))
}

pub fn clicked(host: &mut dyn ServerHost, click: &BlockClick<'_>, builder: bool) -> Option<()> {
    let pos = click.pos;
    let level = host.player(click.player)?.level(host)?;
    let state = level.block_state(host, pos)?;
    let (stands, active) = read_state(&host.block_states(), state);
    if buttons_work(builder, click.stack, host) {
        let at = stands.to_local(in_cell(click.hit.point, pos));
        if let Some((act, _)) = button_at(at) {
            let mut game = Game::at(host, level).with_player(click.player, None);
            if let Act::Turn { around_top } = act {
                turn(&mut game, pos, stands.turned(around_top)?);
                return Some(());
            }
            let count = |guide: &Guide| guide.cells(stands, builder).len();
            return press(&mut game, pos, act, count);
        }
    }
    let stack = click.stack?;
    if builder && active && host.item_block(stack.item()).is_some() {
        return builder::build(host, level, click, stands);
    }
    let (mut game, colour) = elevator::clicked(host, click)?;
    change(&mut game, pos, |guide| guide.colour = colour.rgb());
    Some(())
}

fn change<R>(game: &mut Game, pos: [i32; 3], how: impl FnOnce(&mut Guide) -> R) -> Option<R> {
    let done = game.native_with_mod_block_entity(pos, |entity| {
        let mut guide = read(&entity.nbt);
        let done = how(&mut guide);
        write(&mut entity.nbt, &guide);
        done
    });
    game.sync(pos);
    done
}

/// Does what a button does and tells the player.
fn press(
    game: &mut Game,
    pos: [i32; 3],
    act: Act,
    count: impl FnOnce(&Guide) -> usize,
) -> Option<()> {
    let cap = settings().guide.max_half_axis;
    let (changed, guide) = change(game, pos, |guide| (guide.press(act, cap), *guide))?;
    let line = match changed? {
        Changed::Size => {
            let corners = guide.corners().map(|v| Text::literal(v.to_string()));
            Text::translate("openblocks.misc.change_box_size", corners.to_vec())
        }
        Changed::Mode => {
            let name = Text::translate(guide.mode.key(), vec![]);
            Text::translate("openblocks.misc.change_mode", vec![name])
        }
    };
    let total = Text::literal(count(&guide).to_string());
    let total = Text::translate("openblocks.misc.total_blocks", vec![total]);
    let player = game.player().and_then(|id| game.host.player(id))?;
    for line in [line, total] {
        let _ = player.tell(game.host, line);
    }
    Some(())
}

/// Whether a block, by its state as commands write it, is a guide, and whether a builder guide.
fn guide_of(state: &str) -> Option<bool> {
    let name = state.split('[').next().unwrap_or_default();
    match name {
        GUIDE => Some(false),
        BUILDER => Some(true),
        _ => None,
    }
}

/// The button the crosshair is on: its guide, and its box in the guide's cell
/// (`BlockGuide#onSelected`).
fn pointed_at(host: &dyn ClientHost) -> Option<([i32; 3], Corners)> {
    let Some(CrosshairTarget::Block {
        pos, state, hit, ..
    }) = host.crosshair_target()
    else {
        return None;
    };
    let pos = [pos.x, pos.y, pos.z];
    let builder = guide_of(&host.block_state_string(state)?)?;
    if !buttons_work(builder, host.local_held_stack(Hand::Main).as_ref(), host) {
        return None;
    }
    let (stands, _) = read_state(&host.block_states(), state);
    let (_, corners) = button_at(stands.to_local(in_cell(hit.point, pos)))?;
    Some((pos, stands.box_to_world(corners)))
}

pub fn block_highlight(host: &dyn ClientHost) -> Flow {
    if pointed_at(host).is_some() {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// The twelve edges of the button's box, in the game's own outline colour.
pub fn draw_outline(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    const OUTLINE: u32 = 0x6600_0000;
    const WIDTH: f32 = 2.0;
    let Some((pos, corners)) = pointed_at(host) else {
        return;
    };
    let corner = |x: usize, y: usize, z: usize| {
        let [x, y, z] = [corners[x][0], corners[y][1], corners[z][2]];
        [
            x + f64::from(pos[0]),
            y + f64::from(pos[1]),
            z + f64::from(pos[2]),
        ]
    };
    let mut lines = Vec::with_capacity(12);
    for a in 0..2 {
        for b in 0..2 {
            lines.push(WorldLine::new(
                corner(0, a, b),
                corner(1, a, b),
                OUTLINE,
                WIDTH,
                WorldDepth::Tested,
            ));
            lines.push(WorldLine::new(
                corner(a, 0, b),
                corner(a, 1, b),
                OUTLINE,
                WIDTH,
                WorldDepth::Tested,
            ));
            lines.push(WorldLine::new(
                corner(a, b, 0),
                corner(a, b, 1),
                OUTLINE,
                WIDTH,
                WorldDepth::Tested,
            ));
        }
    }
    if let Err(error) = event.draw.lines(&lines) {
        log::debug!("a guide's button has no outline: {error:?}");
    }
}

/// A click on a guide never uses the item in the air as well: the original's client takes every
/// such click for done.
pub fn right_click_item(host: &HostSide, event: &mut RightClickItemEvent<'_>) {
    let HostSide::Client(host) = host else {
        return;
    };
    let on_guide = match host.crosshair_target() {
        Some(CrosshairTarget::Block { state, .. }) => host
            .block_state_string(state)
            .is_some_and(|state| guide_of(&state).is_some()),
        _ => false,
    };
    let sneaks = host
        .local_player()
        .and_then(|player| player.entity().is_shift_key_down(&**host));
    if on_guide && sneaks != Some(true) {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Consume;
    }
}
