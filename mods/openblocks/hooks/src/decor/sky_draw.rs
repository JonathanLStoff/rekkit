//! Draws the hole an active sky block is. Its faces are drawn right after the sky, without any
//! colour but with their depth: whatever the world draws behind them later is hidden, and what was
//! there already, the sky, stays. The original marks the place in the stencil and draws the sky
//! once more there; the fog-coloured cube it draws first is wholly covered by that.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::decor::sky_draw::{VIEW, faces};

use super::sky::{SKY, shows_sky};

const PIPELINE: &str = "openblocks:sky_hole";
/// Its box for the view: one that comes into view would be drawn a picture too late.
const REACH: f32 = 512.0;

/// The active ones the last picture asked for, in this game window.
static ACTIVE: Mutex<BTreeSet<[i32; 3]>> = Mutex::new(BTreeSet::new());
static HOLE: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(SKY);
    r.block_entity_part_on_block(block, Hole);
}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    if let Ok(id) = Identifier::parse(PIPELINE) {
        let (blend, depth) = (PipelineBlend::Translucent, WorldDepth::Tested);
        event
            .pipelines
            .push(RenderPipeline::new(id.clone(), id, blend, depth).writes_depth());
    }
}

/// At the start and after each reload, which makes the old one useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let found = Identifier::parse(PIPELINE).map(|id| assets.render_pipeline(&id));
    *lock(&HOLE) = match found {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("the sky block shows no sky: {other:?}");
            None
        }
    };
}

pub fn render_level_stage(event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterSky {
        return;
    }
    let active = std::mem::take(&mut *lock(&ACTIVE));
    let Some(pipeline) = lock(&HOLE).filter(|_| !active.is_empty()) else {
        return;
    };
    let quads: Vec<_> = faces(event.view.camera, &active)
        .into_iter()
        .map(|corners| PipelineQuad::spanning(corners, 0))
        .collect();
    if let Err(error) = event.draw.pipeline_quads(pipeline, &quads) {
        log::debug!("the sky block draws nothing: {error:?}");
    }
}

struct Hole;

#[mod_api::horizon_part]
impl BlockPart for Hole {}

#[mod_api::horizon_part]
impl BlockEntityPart for Hole {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        if shows_sky(&state) {
            lock(&ACTIVE).insert(event.pos);
        }
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = VIEW;
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-REACH, -REACH, -REACH, REACH, REACH, REACH];
    }
}
