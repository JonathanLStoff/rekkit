// The mod's screens: what the domain's `gui` lays out, drawn with the engine's sprites, and its
// buttons, data slots and typing.

use super::bridge;
use super::rp2;
use rp2::control::panel;
use rp2::control::rig::Device;
use rp2::gui::{self, Op};
use rp2::machine::project_table;

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Batch = super::super::HudBatch;

/// The mod's block whose screen is open, with its data slots.
fn shown<'a>(game: &'a Game) -> Option<(&'a str, &'a [i32])> {
    let s = game.shown_native_screen()?;
    s.block
        .starts_with("rustpower_2:")
        .then_some((s.block.as_str(), s.data.as_slice()))
}

pub fn draw(game: &Game, block: &str, data: &[i32], batch: &mut Batch, origin: [f32; 2]) {
    let time = game.native_clock().map_or(0, |c| c.game_time);
    let [ox, oy] = origin;
    let sprites = &game.gui.atlas.sprites;
    for op in gui::draw(block, data, time) {
        match op {
            Op::Sprite {
                name,
                src,
                dst,
                rgb,
            } => {
                let Some(mut r) = sprites.get(name).copied() else {
                    continue;
                };
                // As `native_sprite`, but tinted.
                let (du, dv) = ((r.u1 - r.u0) / r.w as f32, (r.v1 - r.v0) / r.h as f32);
                r.u0 += src[0] * du;
                r.v0 += src[1] * dv;
                r.u1 = r.u0 + src[2] * du;
                r.v1 = r.v0 + src[3] * dv;
                let [_, red, green, blue] = rgb.to_be_bytes();
                let color = super::super::rgba(red, green, blue, 255);
                batch.rect_uv(ox + dst[0], oy + dst[1], dst[2], dst[3], r, color);
            }
            Op::Fill { rect, rgb } => {
                let rect = [ox + rect[0], oy + rect[1], rect[2], rect[3]];
                game.native_fill(batch, rect, 0xFF00_0000 | rgb);
            }
            Op::Text {
                text,
                at,
                rgb,
                shadow,
                centered,
            } => {
                let left = if centered {
                    (game.native_text_width(&text) / 2.0).floor()
                } else {
                    0.0
                };
                let at = [ox + at[0] - left, oy + at[1]];
                game.native_text(batch, &text, at, rgb, shadow);
            }
        }
    }
}

/// Sends menu button `id` of the open screen.
fn send(game: &Game, id: i32) {
    use horizon_protocol::packets::play::{ContainerButtonClick, Serverbound};
    let menu = game.remote.as_ref().and_then(|r| r.menu.as_ref());
    if let Some(&(container, _)) = menu {
        game.send(Serverbound::ContainerButtonClick(ContainerButtonClick {
            container,
            button: id,
        }));
    }
}

/// A left press with an empty cursor: on the assembler's empty template slots, or with shift on
/// the project table's result.
pub fn pressed(
    game: &Game,
    rect: [f32; 4],
    mouse: [f32; 2],
    button: i32,
    shift: bool,
    canceled: &mut bool,
) {
    if *canceled || button != 0 || game.carried.is_some() {
        return;
    }
    let Some((block, data)) = shown(game) else {
        return;
    };
    let at = [mouse[0] - rect[0], mouse[1] - rect[1]];
    if shift && block == project_table::BLOCK_ID && project_table::on_result(at) {
        if let Some(me) = game.remote.as_ref().map(|r| r.entity_id) {
            send(game, project_table::craft_many_by(me));
        }
        *canceled = true;
        return;
    }
    // The press goes on: on a slot that holds a template it picks that up.
    if let Some(id) = gui::template_click(block, data, at) {
        send(game, id);
    }
}

fn terminal(game: &Game) -> bool {
    shown(game).is_some_and(|(block, data)| {
        matches!(block, "rustpower_2:display" | "rustpower_2:monitor")
            && data.get(1).is_none_or(|&bus| bus == 0)
    })
}

/// A key at the terminal: every key but Escape is the computer's, so the inventory key types
/// its letter and closes nothing.
pub fn key(game: &Game, key: &str, modifiers: u32, canceled: &mut bool) {
    if *canceled || !terminal(game) || key == "key.keyboard.escape" {
        return;
    }
    *canceled = true;
    let (shift, control) = (modifiers & 1 != 0, modifiers & 2 != 0);
    if let Some(byte) = panel::key_byte(key, shift, control) {
        send(game, panel::KEY + i32::from(byte));
    }
}

/// A character typed at the terminal.
pub fn typed(game: &Game, c: char, modifiers: u32, canceled: &mut bool) {
    if *canceled || !terminal(game) {
        return;
    }
    *canceled = true;
    // Control and a letter came as a key.
    if modifiers & 2 != 0 {
        return;
    }
    if let Some(byte) = panel::char_byte(c).filter(|b| (32..127).contains(b)) {
        send(game, panel::KEY + i32::from(byte));
    }
}

/// Button `id` of the entity's screen, on the server.
pub fn button(entity: &mut Entity, id: i32) {
    if Device::is(&entity.id) {
        super::computer::button(entity, id);
        return;
    }
    let block = entity.id.clone();
    bridge::with_domain(entity, |e| {
        let full: Vec<bool> = e.items.iter().map(Option::is_some).collect();
        let filled = |i: usize| full.get(i).copied().unwrap_or(false);
        gui::press(&block, &mut e.nbt, id, filled);
    });
}

/// After a block's tick: its gauges' history and the data slots its screen shows.
pub fn sync(entity: &mut Entity) {
    let block = entity.id.clone();
    bridge::with_domain(entity, |e| {
        let full: Vec<bool> = e.items.iter().map(Option::is_some).collect();
        let filled = |i: usize| full.get(i).copied().unwrap_or(false);
        gui::track_flow(&mut e.nbt);
        if block == "rustpower_2:assembler" {
            gui::keep_skipped(&mut e.nbt, filled);
        }
        if let Some(data) = gui::data(&block, &e.nbt, filled) {
            e.data = data;
        }
    });
}
