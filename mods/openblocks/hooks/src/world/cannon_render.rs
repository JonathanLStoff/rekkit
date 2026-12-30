//! Draws the cannon (`TileEntityCannonRenderer`): no block model does, for it turns and recoils.

use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::world::cannon_render::{line, parts};
use rekkit_hooks::model_box::{ModelBox, Quad};

use super::cannon::{CANNON, standing};

const SPRITE: &str = "openblocks:models/cannon";
const POINTER: &str = "openblocks:pointer";
const BLACK: u32 = 0xFF00_0000;
/// In pixels. The game of the original leaves this width set for whoever draws a line next.
const WIDTH: f32 = 2.0;
/// Its line leaves the block: the cannon is drawn while this many blocks around it are in view.
const REACH: f32 = 32.0;

/// The lines of the cannons drawn in this frame, while the player holds the pointer.
static LINES: Mutex<Vec<WorldLine>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(CANNON);
    r.block_entity_part_on_block(block, Drawn);
}

pub fn render_level_stage(event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let lines = std::mem::take(&mut *LINES.lock().unwrap_or_else(PoisonError::into_inner));
    if !lines.is_empty()
        && let Err(error) = event.draw.lines(&lines)
    {
        log::debug!("the cannons' lines are not drawn: {error:?}");
    }
}

struct Drawn;

#[mod_api::horizon_part]
impl BlockPart for Drawn {}

#[mod_api::horizon_part]
impl BlockEntityPart for Drawn {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let standing = standing(event.pos);
        let aim = standing.aim;
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([0.5, 1.0, 0.5]);
        draw.rotate_about([0.0, 1.0, 0.0], (180.0 - aim.yaw) as f32, [0.0; 3]);
        // The model is made upside down.
        draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
        for part in parts(aim.pitch, standing.since_fired) {
            draw.push();
            draw.translate(part.pivot.map(|v| v / 16.0));
            draw.rotate_about([0.0, 0.0, 1.0], part.flip.to_degrees(), [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], part.turn.to_degrees(), [0.0; 3]);
            for (corners, uv) in mirrored(ModelBox::new(part.at, part.size, part.offset)) {
                draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
            }
            draw.pop();
        }
        draw.pop();

        let held = host.local_held_stack(Hand::Main);
        if held.is_some_and(|stack| stack.item().id(host) == POINTER) {
            let points = line(event.pos, aim.motion());
            let way = points
                .windows(2)
                .map(|ends| WorldLine::new(ends[0], ends[1], BLACK, WIDTH, WorldDepth::Tested));
            LINES
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(way);
        }
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let (low, high) = (-REACH, 1.0 + REACH);
        *event.bounds = [low, low, low, high, high, high];
    }
}

/// The sides of a box of a model part with `mirror`: its texture is laid on from the other side in x.
fn mirrored(shape: ModelBox) -> [Quad; 6] {
    let [x, y, z] = shape.at;
    let other = ModelBox {
        at: [-x - shape.size[0], y, z],
        ..shape
    };
    other
        .quads()
        .map(|([a, b, c, d], [left, top, right, bottom])| {
            let corners = [d, c, b, a].map(|[x, y, z]| [-x, y, z]);
            (corners, [right, top, left, bottom])
        })
}
