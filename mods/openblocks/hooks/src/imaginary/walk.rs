use mod_api::*;
use ox::imaginary::walk::{REACH, boxes};

use super::targeting;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn open_to(host: &dyn ServerHost, player: PlayerRef, most: usize) -> Vec<[f64; 6]> {
    let around = || {
        let level = player.level(host)?;
        let at = player.entity().position(host)?;
        let cells = targeting::not_solid(host, player, level, at, REACH)?;
        Some(boxes(&cells, at, most))
    };
    around().unwrap_or_default()
}
