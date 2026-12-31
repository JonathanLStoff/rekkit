//! The projector as a player sees it over its slab: the model, the map, and the cone of light.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::maps::hologram::GROUND;
use ox::maps::projector::is_active;
use ox::maps::projector_draw::{
    MAP, MIDDLE, PLACE, TEXTURE, cone, cone_light, is_in_cone, parts, pose,
};
use rekkit_hooks::model_box::ModelBox;

use super::hologram::see;
use super::projector::{PROJECTOR, read};
use crate::glider::render::light;

const MODEL: &str = "openblocks:models/projector";
/// The cone's pipelines, each with its picture: the plain one and the one with the grid.
const CONES: [[&str; 2]; 2] = [
    [
        "openblocks:projector_cone",
        "openblocks:block/projector_cone",
    ],
    [
        "openblocks:projector_cone_grid",
        "openblocks:block/projector_cone_grid",
    ],
];
/// The picture times the light, see-through where it is.
const SHADER: &str = "openblocks:sprite";
const WHITE: u32 = 0x00FF_FFFF;

/// A cone of this picture.
struct Cone {
    pos: [i32; 3],
    /// Its map stands in it and is drawn over it.
    first: bool,
}

static SHOWN: Mutex<Vec<Cone>> = Mutex::new(Vec::new());
static LOADED: Mutex<[Option<RenderPipelineRef>; 2]> = Mutex::new([None; 2]);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(PROJECTOR);
    r.block_entity_part_on_block(block, Drawn);
}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for [id, sprite] in CONES {
        let [Ok(id), Ok(sprite), Ok(shader)] = [id, sprite, SHADER].map(Identifier::parse) else {
            continue;
        };
        let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
        event.pipelines.push(
            RenderPipeline::new(id, shader, blend, depth)
                .textured(PipelineTexture::Sprite(sprite))
                // A pack that breaks a picture must not stop the game.
                .optional(),
        );
    }
}

/// At the start and after each reload, which makes the old ones useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    *lock(&LOADED) = CONES.map(|[id, _]| {
        let found = assets.render_pipeline(&Identifier::parse(id).ok()?);
        found
            .inspect_err(|error| log::warn!("projectors have no cone, {id}: {error:?}"))
            .ok()
    });
}

pub fn left_the_world() {
    lock(&SHOWN).clear();
}

struct Drawn;

#[mod_api::horizon_part]
impl BlockPart for Drawn {}

#[mod_api::horizon_part]
impl BlockEntityPart for Drawn {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = read(&event.entity.nbt);
        let map = see(state.map_id);
        let draw = &mut *event.draw;
        draw.push();
        let middle = [0.5, 0.0, 0.5];
        draw.rotate_about([0.0, 1.0, 0.0], 90.0 * f32::from(state.rotation), middle);

        draw.push();
        draw.translate(PLACE);
        for part in parts(pose(is_active(state.map_id), draw.game_time())) {
            let turned = |draw: &mut dyn BlockEntityDrawContext, axis, degrees| {
                draw.rotate_about(axis, degrees, [0.0; 3]);
            };
            draw.push();
            draw.translate(MIDDLE.map(|pixels| pixels / 16.0));
            turned(draw, [0.0, 1.0, 0.0], part.turn);
            if let Some(arm) = part.arm {
                draw.translate(arm.foot.map(|pixels| pixels / 16.0));
                turned(draw, [0.0, 1.0, 0.0], arm.turn);
                turned(draw, [1.0, 0.0, 0.0], arm.lean);
            }
            let shape = ModelBox {
                texture: TEXTURE,
                ..ModelBox::new(part.at, part.size, part.offset)
            };
            for (corners, uv) in shape.quads() {
                draw.quad(MODEL, corners, uv, WHITE);
            }
            draw.pop();
        }
        draw.pop();

        if let Some(map) = &map {
            for plane in 0..map.planes.heights.len() {
                let y = MAP + map.planes.height(plane);
                let corners = GROUND.map(|[x, z]| [x, y, z]);
                draw.textured_quad(map.look, corners, map.planes.corners(plane), WHITE);
            }
        }
        draw.pop();

        let block = host.block_state_string(event.state).unwrap_or_default();
        if settings().projector.render_holographic_cone && block.contains("active=true") {
            let first = map.is_some_and(|map| is_in_cone(map.planes.height(0)));
            lock(&SHOWN).push(Cone {
                pos: event.pos,
                first,
            });
        }
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        // Asked for one behind the player too, so its map is still there when they turn round.
        let map = see(read(&event.entity.nbt).map_id);
        let top = MAP + map.map_or(0.0, |map| map.planes.top());
        *event.bounds = [0.0, 0.0, 0.0, 1.0, top.max(1.5), 1.0];
    }
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let cones = {
        let mut shown = lock(&SHOWN);
        match event.stage {
            RenderLevelStage::AfterOpaqueBlocks => {
                let (first, rest) = std::mem::take(&mut *shown)
                    .into_iter()
                    .partition(|cone| cone.first);
                *shown = rest;
                first
            }
            RenderLevelStage::AfterTranslucentBlocks => std::mem::take(&mut *shown),
            _ => return,
        }
    };
    if cones.is_empty() {
        return;
    }
    let settings = settings();
    let grid = settings.projector.render_holographic_grid;
    let Some(pipeline) = lock(&LOADED)[usize::from(grid)] else {
        return;
    };
    let quads: Vec<_> = cones
        .iter()
        .flat_map(|Cone { pos, .. }| {
            let foot = pos.map(f64::from);
            let bright = match cone_light(settings.projector.brightness) {
                Some(level) => ox::glider::render::brightness(level, 0, 0.0),
                None => light(host, foot.map(|at| at + 0.5)).unwrap_or(1.0),
            };
            let grey = (bright.clamp(0.0, 1.0) * 255.0) as u32;
            let colour = 0xFF00_0000 | grey << 16 | grey << 8 | grey;
            cone(grid).map(|(corners, uv)| {
                let corners = corners.map(|at| std::array::from_fn(|i| foot[i] + at[i]));
                PipelineQuad::new(corners, uv, colour)
            })
        })
        .collect();
    if let Err(error) = event.draw.pipeline_quads(pipeline, &quads) {
        log::debug!("the projectors' cones are not drawn: {error:?}");
    }
}
