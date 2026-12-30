//! The boxes in which the server lets a player through the crayon's blocks. The client needs none: it
//! holds a state without collision there (`targeting`), and moves its player by that.

use mod_api::*;
use ox::imaginary::walk::{REACH, boxes};

use super::targeting;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// At most `most` boxes, for `simple::ropeladder`, which sets a player's only list of them.
pub fn open_to(host: &dyn ServerHost, player: PlayerRef, most: usize) -> Vec<[f64; 6]> {
    let around = || {
        let level = player.level(host)?;
        let at = player.entity().position(host)?;
        let cells = targeting::not_solid(host, player, level, at, REACH)?;
        Some(boxes(&cells, at, most))
    };
    around().unwrap_or_default()
}
