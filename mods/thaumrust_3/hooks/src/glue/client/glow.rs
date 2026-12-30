//! A sprite drawn at full light and added to what is behind it, as quads anywhere in the world.

use mod_api::*;
use std::sync::{Mutex, PoisonError};

/// Its shader is the sprite in the colour of the quad, without the texels of alpha 0.1 or less.
const SHADER: &str = "thaumrust_3:runes";

/// One such sprite: call the methods from the hooks they name.
pub struct Glow {
    id: &'static str,
    /// A sprite of the block atlas.
    sheet: &'static str,
    pipeline: Mutex<Option<RenderPipelineRef>>,
}

impl Glow {
    pub const fn new(id: &'static str, sheet: &'static str) -> Self {
        Self {
            id,
            sheet,
            pipeline: Mutex::new(None),
        }
    }

    /// `register_render_pipelines`.
    pub fn pipelines(&self, event: &mut RegisterRenderPipelinesEvent<'_>) {
        let parsed = [self.id, SHADER, self.sheet].map(Identifier::parse);
        let [Ok(id), Ok(shader), Ok(sheet)] = parsed else {
            return;
        };
        let pipeline = RenderPipeline::new(id, shader, PipelineBlend::Additive, WorldDepth::Tested);
        let pipeline = pipeline.textured(PipelineTexture::Sprite(sheet));
        event.pipelines.push(pipeline.optional());
    }

    /// `client_setup` and `client_resources_reloaded`: a reload makes the pipeline anew.
    pub fn resources_loaded(&self, host: &dyn ClientHost) {
        let found = Identifier::parse(self.id)
            .ok()
            .and_then(|id| host.render_assets().render_pipeline(&id).ok());
        if found.is_none() {
            log::error!("no pipeline {}: it is not drawn", self.id);
        }
        *self.pipeline.lock().unwrap_or_else(PoisonError::into_inner) = found;
    }

    /// `submit_custom_geometry`.
    pub fn draw(&self, event: &mut SubmitCustomGeometryEvent<'_>, quads: &[PipelineQuad]) {
        let pipeline = *self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(pipeline) = pipeline.filter(|_| !quads.is_empty()) else {
            return;
        };
        // Refused only when other mods have used up the view's quads: it misses a frame.
        if let Err(error) = event.draw.pipeline_quads(pipeline, quads) {
            log::debug!("{} is not drawn: {error:?}", self.id);
        }
    }
}

/// A colour of parts from 0 to 1 as 0xAARRGGBB.
pub fn argb(alpha: f32, [r, g, b]: [f32; 3]) -> u32 {
    [alpha, r, g, b]
        .map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u32)
        .into_iter()
        .fold(0, |all, part| all << 8 | part)
}

/// The world directions that are right, up and back out of the screen.
pub fn axes(camera: &Camera) -> [[f64; 3]; 3] {
    [0, 1, 2].map(|row| [0, 4, 8].map(|column| f64::from(camera.view[column + row])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_packed_alpha_first() {
        assert_eq!(argb(1.0, [0.0, 0.5, 2.0]), 0xFF00_80FF);
        assert_eq!(argb(0.4, [1.0, 0.6, 1.0]), 0x66FF_99FF);
    }
}
