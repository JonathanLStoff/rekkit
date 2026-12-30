//! Draws the vacuum hopper (`TileEntityVacuumHopperRenderer`): its body, and a valve on each side
//! it hands something out through, as they are chosen now.

use mod_api::*;
use ox::machines::sides::{Direction, SideConfig};
use ox::machines::vacuumhopper_render::{BODY, Part, lay, valve};
use rekkit_hooks::model_box::{ModelBox, Quad};

use super::vacuumhopper::read;

pub const SPRITE: &str = "openblocks:models/vacuumhopper";

/// Every face of it, in blocks from the block's low corner.
pub fn faces([items, xp]: &[SideConfig; 2]) -> Vec<Quad> {
    let mut faces = Vec::new();
    let mut add = |side: Direction, (at, size, offset): Part| {
        for (corners, uv) in ModelBox::new(at, size, offset).quads() {
            faces.push((corners.map(|corner| lay(side, corner)), uv));
        }
    };
    add(Direction::Up, BODY);
    for side in Direction::ALL {
        for part in valve(items, xp, side).into_iter().flatten() {
            add(side, part);
        }
    }
    faces
}

pub fn draw(event: &mut BlockEntitySubmitEvent<'_>) {
    for (corners, uv) in faces(&read(&event.entity.nbt).sets) {
        event.draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
}
