//! Draws the auto anvil (`TileEntityAutoAnvilRenderer`).

use mod_api::*;
use ox::machines::autoanvil_render::{PARTS, TEXTURE, stand};
use rekkit_hooks::model_box::{ModelBox, Quad};

pub const SPRITE: &str = "openblocks:models/autoanvil";

/// Every face of one with this axis, in blocks from the block's low corner.
pub fn faces(axis: &str) -> Vec<Quad> {
    let boxes = PARTS.map(|(at, size, offset)| ModelBox {
        texture: TEXTURE,
        ..ModelBox::new(at, size, offset)
    });
    let faces = boxes.iter().flat_map(ModelBox::quads);
    faces
        .map(|(corners, uv)| (corners.map(|corner| stand(axis, corner)), uv))
        .collect()
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let state = host.block_state_string(event.state).unwrap_or_default();
    let axis = if state.contains("axis=x") { "x" } else { "z" };
    for (corners, uv) in faces(axis) {
        event.draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
}
