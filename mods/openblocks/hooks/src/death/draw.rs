//! Draws the grave (`TileEntityGraveRenderer`): no block model does, for its bed of earth shows on
//! soil only and it bears a name.

use mod_api::*;
use ox::death::draw::{
    EARTH, EARTH_AT, LEAN, NAME_LEAN, STONE, Slab, name_at, name_scale, stone_at,
};
use ox::decor::donation_station::turn;
use rekkit_hooks::model_box::ModelBox;

use super::grave::{GRAVE, is_on_soil, name_of};
use crate::decor::mirrored;

const SPRITE: &str = "openblocks:models/grave";
const TEXTURE: [f32; 2] = [128.0, 32.0];
const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(GRAVE);
    r.block_entity_part_on_block(block, Drawn);
}

struct Drawn;

#[mod_api::horizon_part]
impl BlockPart for Drawn {}

#[mod_api::horizon_part]
impl BlockEntityPart for Drawn {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let on_soil = is_on_soil(&event.entity.nbt);
        let name = name_of(&event.entity.nbt);
        let state = host.block_state_string(event.state).unwrap_or_default();
        let facing = state
            .split_once("facing=")
            .map_or("", |(_, rest)| rest.split([',', ']']).next().unwrap_or(""));
        let draw = &mut *event.draw;
        draw.push();
        // The model is made upside down.
        draw.translate([0.5, 1.0, 0.5]);
        draw.rotate_about(X, 180.0, [0.0; 3]);
        draw.rotate_about(Y, turn(facing), [0.0; 3]);
        slab(draw, STONE, stone_at(on_soil), LEAN);
        if on_soil {
            slab(draw, EARTH, EARTH_AT, [0.0; 2]);
        }
        if !name.is_empty() {
            let text = Text::literal(name);
            let width = draw.text_width(&text).unwrap_or(0.0);
            let scale = name_scale(width);
            draw.translate(name_at(on_soil));
            draw.translate([-scale * width / 2.0, 0.0, 0.0]);
            draw.scale([scale; 3]);
            draw.rotate_about(X, NAME_LEAN[0], [0.0; 3]);
            draw.rotate_about(Z, NAME_LEAN[1], [0.0; 3]);
            let _ = draw.text(&text, [0.0; 2], 0, false, None);
        }
        draw.pop();
    }
}

fn slab(draw: &mut dyn BlockEntityDrawContext, slab: Slab, at: [f32; 3], lean: [f32; 2]) {
    draw.push();
    draw.translate(at.map(|v| v / 16.0));
    // A part of a model turns about z last.
    draw.rotate_about(Z, lean[1], [0.0; 3]);
    draw.rotate_about(X, lean[0], [0.0; 3]);
    let shape = ModelBox {
        texture: TEXTURE,
        ..ModelBox::new(slab.at, slab.size, slab.texture)
    };
    for (corners, uv) in mirrored(shape) {
        draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
    draw.pop();
}
