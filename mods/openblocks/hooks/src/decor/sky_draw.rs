use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::decor::sky_draw::{Hull, Mark, VIEW};

use super::sky::{SKY, shows_sky};

const PIPELINE: &str = "openblocks:sky_hole";
const REACH: f32 = 512.0;

static ACTIVE: Mutex<Vec<[i32; 3]>> = Mutex::new(Vec::new());
static SHOWS: Mutex<Vec<(BlockState, bool)>> = Mutex::new(Vec::new());
static HULL: Mutex<Option<(Mark, Hull)>> = Mutex::new(None);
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
    lock(&SHOWS).clear();
    let active = std::mem::take(&mut *lock(&ACTIVE));
    let Some(pipeline) = lock(&HOLE).filter(|_| !active.is_empty()) else {
        return;
    };
    let mark = Mark::of(&active);
    let mut hull = lock(&HULL);
    if hull.as_ref().is_none_or(|(of, _)| *of != mark) {
        *hull = Some((mark, Hull::of(&active)));
    }
    let seen = hull.as_ref().map(|(_, hull)| hull.seen(event.view.camera));
    let quads: Vec<_> = seen
        .unwrap_or_default()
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
        let mut known = lock(&SHOWS);
        let found = known.iter().find(|(state, _)| *state == event.state);
        let shows = match found {
            Some(&(_, shows)) => shows,
            None => {
                let state = host.block_state_string(event.state).unwrap_or_default();
                let shows = shows_sky(&state);
                known.push((event.state, shows));
                shows
            }
        };
        if shows {
            lock(&ACTIVE).push(event.pos);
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
