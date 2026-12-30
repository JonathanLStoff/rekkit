//! Draws the fan (`TileEntityFanRenderer`): no block model does, for its blade turns.

use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::transport::fan::Fan;
use ox::transport::fan_render::{Blades, FRAME, Part, TEXTURE, blade};
use rekkit_hooks::model_box::ModelBox;

use super::fan::{FAN, read};

const SPRITE: &str = "openblocks:models/fan";
/// How far the ring reaches out of the block, and more.
const MARGIN: f32 = 0.25;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(FAN);
    r.block_entity_part_on_block(block, Drawn);
}

static BLADES: LazyLock<Mutex<Blades>> = LazyLock::new(Mutex::default);

fn blades() -> MutexGuard<'static, Blades> {
    BLADES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A tick of the client's fan at `pos`.
pub fn turn(pos: [i32; 3], fan: Fan, now: i64) {
    blades().tick(pos, fan.speed(), now);
}

struct Drawn;

#[mod_api::horizon_part]
impl BlockPart for Drawn {}

#[mod_api::horizon_part]
impl BlockEntityPart for Drawn {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let fan = read(&event.entity.nbt);
        let draw = &mut *event.draw;
        let turned = blades().at(event.pos, fan.speed(), draw.partial());
        draw.push();
        // The model is made upside down.
        draw.translate([0.5, 1.0, 0.5]);
        draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], fan.angle, [0.0; 3]);
        for part in &FRAME {
            draw_part(draw, part);
        }
        draw_part(draw, &blade(turned));
        draw.pop();
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let (low, high) = (-MARGIN, 1.0 + MARGIN);
        *event.bounds = [low, low, low, high, high, high];
    }
}

fn draw_part(draw: &mut dyn BlockEntityDrawContext, part: &Part) {
    draw.push();
    draw.translate(part.pivot.map(|v| v / 16.0));
    draw.rotate_about(part.axis, part.turn.to_degrees(), [0.0; 3]);
    let shape = ModelBox {
        texture: TEXTURE,
        ..ModelBox::new(part.at, part.size, part.offset)
    };
    for (corners, uv) in shape.quads() {
        draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
    draw.pop();
}
