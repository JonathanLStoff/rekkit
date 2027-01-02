//! What a computer's viewers and the server tell each other. The server believes no one: a message counts only
//! from a player close to that computer.

use super::{computers, screen};
use mod_api::*;
use std::sync::OnceLock;

/// Blocks a player may be away (`isUseableByPlayer`), squared.
const REACH: f64 = 64.0;
/// The most characters one paste may hold.
const PASTE: usize = 128;

/// A computer's screen, for the players who look at it. `open` also opens it.
#[derive(PayloadCodec)]
pub struct Shown {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub open: bool,
    pub on: bool,
    pub coloured: bool,
    pub width: i32,
    pub height: i32,
    /// The cursor from 0, -1 when it does not blink.
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub cursor_colour: u8,
    pub cells: Vec<u8>,
    pub turtle: bool,
}

/// What a viewer does: see `screen::Did`.
#[derive(PayloadCodec)]
pub struct Input {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub what: u8,
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub text: String,
}

pub struct Senders {
    pub shown: ToClient<Shown>,
    pub input: ToServer<Input>,
}

pub static SENDERS: OnceLock<Senders> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let shown =
        view.play_to_client_typed::<Shown>(PayloadId("computercraft:shown".into()), |value, _| {
            screen::shown(value);
            Ok(())
        });
    let input =
        view.play_to_server_typed::<Input>(PayloadId("computercraft:input".into()), |value, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            let pos = [value.x, value.y, value.z];
            let at = player.entity().position(&*host).ok_or("no position")?;
            let far: f64 = (0..3)
                .map(|i| (at[i] - f64::from(pos[i]) - 0.5).powi(2))
                .sum();
            let level = player.level(&*host).ok_or("no level")?;
            if far > REACH || value.text.len() > PASTE * 4 {
                return Err("too far from the computer".into());
            }
            computers::input(level.dimension_id(), pos, player.uuid(), &value);
            Ok(())
        });
    let _ = SENDERS.set(Senders { shown, input });
}
