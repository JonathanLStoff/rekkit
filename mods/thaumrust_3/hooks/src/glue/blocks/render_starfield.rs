//! Draws the star field on the walls of open holes and in linked mirrors, the glass of mirrors, and makes the
//! holes' sparkles. Where and what is in `tc::render::starfield`.

use crate::glue::client::{particle_light, particles};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::machine;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use tc::crystal_cluster::{FACING, facing_from_name};
use tc::magic_mirror::LINKED;
use tc::portable_hole::{self, Hole};
use tc::render::starfield::{
    BLOCK_SPARKLE, DATA_LEN, EDGE_SPARKLE, FIELD_LAYERS, FRESH_TICKS, Face, Neighbour, SIDES,
    TINT_SEED, TUNNEL_LAYERS, axis_color, edge_sparkles, hole_faces, mirror_faces, mirror_sheen,
    seen, shader_data,
};

/// The pipelines in the order they are drawn: id, shader, sheet, blend.
const PIPELINES: [(&str, &str, &str, PipelineBlend); 4] = [
    (
        "thaumrust_3:star_tunnel",
        "thaumrust_3:starfield",
        "thaumrust_3:block/star_tunnel",
        PipelineBlend::Translucent,
    ),
    (
        "thaumrust_3:star_field",
        "thaumrust_3:starfield",
        "thaumrust_3:block/star_field",
        PipelineBlend::Additive,
    ),
    // The sheet times the colour, without the texels of alpha 0.1 or less.
    (
        "thaumrust_3:mirror_sheen",
        "thaumrust_3:runes",
        "thaumrust_3:block/mirror_sheen",
        PipelineBlend::Translucent,
    ),
    (
        "thaumrust_3:mirror_glass",
        "thaumrust_3:runes",
        "thaumrust_3:block/mirror_glass",
        PipelineBlend::Translucent,
    ),
];
/// The numbers `starfield.wgsl` reads. The runes' shader has none.
const BUFFER: &str = "stars";
/// Two quads each, of the 4,096 all mods share in a view.
const MOST_FACES: usize = 1200;

pub fn register(r: &mut dyn Registrar) {
    let hole = r.block_entity_type_key(portable_hole::BLOCK);
    if let Err(error) = r.block_entity_part(&hole, HoleLook) {
        log::error!("holes show no stars: {error:?}");
    }
    let mirror = r.block_entity_type_key(tc::magic_mirror::BLOCK);
    if let Err(error) = r.block_entity_part(&mirror, MirrorLook) {
        log::error!("mirrors show no stars: {error:?}");
    }
}

/// What a client shows of one hole or mirror.
struct Shown {
    faces: Vec<Face>,
    glass: Option<Glass>,
    hole: bool,
    /// Whether it had its tick since the last `client_tick`.
    ticked: bool,
}

/// The pane of a mirror: a sheen over the stars, or the flat glass of one without a link.
#[derive(Clone, Copy)]
struct Glass {
    face: Face,
    /// How bright the world is there, as a grey.
    light: u32,
    linked: bool,
}

struct Sky {
    dimension: String,
    shown: Option<HashMap<[i32; 3], Shown>>,
    pipelines: [Option<RenderPipelineRef>; 4],
}

impl Sky {
    /// What is shown in this dimension.
    fn enter(&mut self, dimension: &str) -> &mut HashMap<[i32; 3], Shown> {
        if self.dimension != dimension {
            self.dimension = dimension.into();
            self.shown = None;
        }
        self.shown.get_or_insert_default()
    }
}

fn sky() -> MutexGuard<'static, Sky> {
    static SKY: Mutex<Sky> = Mutex::new(Sky {
        dimension: String::new(),
        shown: None,
        pipelines: [None; 4],
    });
    SKY.lock().unwrap_or_else(PoisonError::into_inner)
}

fn neighbours(host: &dyn ClientHost, pos: [i32; 3]) -> Option<[Neighbour; 6]> {
    let level = host.level(host.dimension())?;
    let states = host.block_states();
    Some(SIDES.map(|side| {
        let step = side.offset();
        let at = std::array::from_fn(|i| pos[i] + step[i]);
        let state = level.block_state(host, at);
        let block = level.block(host, at);
        Neighbour {
            solid: state.and_then(|state| states.is_solid_render(state)) == Some(true),
            hole: block.is_some_and(|block| block.id(host) == portable_hole::BLOCK),
        }
    }))
}

struct HoleLook;

#[mod_api::horizon_part]
impl BlockPart for HoleLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for HoleLook {
    /// Its age, so that a client can tell one that opens from one it comes to see.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let hole: Hole = machine::load(&event.entity.nbt).unwrap_or_default();
        let mut sent = Compound::default();
        sent.insert(AGE.into(), Tag::Int(hole.age().into()));
        Some(sent)
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let pos = event.pos;
        let Some(around) = neighbours(host, pos) else {
            return;
        };
        let shown = Shown {
            faces: hole_faces(pos, around),
            glass: None,
            hole: true,
            ticked: true,
        };
        let new = sky().enter(host.dimension()).insert(pos, shown).is_none();
        let opens = match event.entity.nbt.get(&AGE.into()) {
            Some(Tag::Int(age)) => (*age as u64) < FRESH_TICKS,
            _ => false,
        };
        if new && opens {
            particle_light::block_sparkle(host, pos, Some(BLOCK_SPARKLE), 1);
        }
        for at in edge_sparkles(pos, around, || particles::draws::<1>()[0]) {
            particle_light::sparkle(host, at, particle_light::SPARKLE_SIZE, EDGE_SPARKLE, 0.0);
        }
    }
}

const AGE: &str = "age";

struct MirrorLook;

#[mod_api::horizon_part]
impl BlockPart for MirrorLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for MirrorLook {
    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let pos = event.pos;
        let state = host
            .level(host.dimension())
            .and_then(|level| level.block_state(&*host, pos))
            .and_then(|state| host.block_state_string(state));
        let Some((facing, linked)) = state.and_then(|state| mirror_look(&state)) else {
            return;
        };
        let faces = if linked {
            mirror_faces(pos, facing).into()
        } else {
            Vec::new()
        };
        let shown = Shown {
            faces,
            glass: Some(Glass {
                face: mirror_sheen(pos, facing),
                light: light(host, pos),
                linked,
            }),
            hole: false,
            ticked: true,
        };
        sky().enter(host.dimension()).insert(pos, shown);
    }
}

/// Where a mirror looks and whether it has a link, from its state's name.
fn mirror_look(state: &str) -> Option<(Side, bool)> {
    let (_, properties) = state.trim_end_matches(']').split_once('[')?;
    let get = |key: &str| {
        let mut pairs = properties
            .split(',')
            .filter_map(|pair| pair.split_once('='));
        pairs.find_map(|(name, value)| (name == key).then_some(value))
    };
    Some((facing_from_name(get(FACING)?)?, get(LINKED) == Some("true")))
}

/// The light at `pos` as a grey: a pipeline's quads are not lit by the world.
fn light(host: &dyn ClientHost, pos: [i32; 3]) -> u32 {
    let level = host.level(host.dimension());
    let level = level.and_then(|level| {
        let sky = level.brightness(host, LightLayer::Sky, pos)?;
        let dark = level.get_sky_darken(host).unwrap_or(0);
        let block = level.brightness(host, LightLayer::Block, pos)?;
        Some((sky - dark).max(block))
    });
    grey(level.unwrap_or(15))
}

/// The original's brightness of a light level, never quite black.
fn grey(level: i32) -> u32 {
    let dark = 1.0 - level.clamp(0, 15) as f32 / 15.0;
    let bright = (1.0 - dark) / (dark * 3.0 + 1.0) * 0.95 + 0.05;
    let part = (bright * 255.0).round() as u32;
    0xFF00_0000 | part << 16 | part << 8 | part
}

/// `client_tick_post`, when holes and mirrors have had their tick. Forgets those that are gone; a hole that
/// closed sparkles once more.
pub fn client_tick(host: &mut dyn ClientHost) {
    if host.local_player().is_none() {
        sky().shown = None;
        return;
    }
    if host.is_paused() {
        return;
    }
    let mut gone = Vec::new();
    sky().enter(host.dimension()).retain(|pos, shown| {
        let stays = std::mem::take(&mut shown.ticked);
        if !stays && shown.hole {
            gone.push(*pos);
        }
        stays
    });
    for pos in gone {
        // One that only went out of reach is still a hole, or not loaded.
        let closed = host.level(host.dimension()).is_some_and(|level| {
            let block = level.block(&*host, pos);
            level.is_loaded(&*host, pos)
                && block.is_some_and(|block| block.id(&*host) != portable_hole::BLOCK)
        });
        if closed {
            particle_light::block_sparkle(host, pos, Some(BLOCK_SPARKLE), 1);
        }
    }
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for (index, (id, shader, sheet, blend)) in PIPELINES.into_iter().enumerate() {
        let (Ok(id), Ok(shader), Ok(sheet)) = (
            Identifier::parse(id),
            Identifier::parse(shader),
            Identifier::parse(sheet),
        ) else {
            continue;
        };
        let mut pipeline = RenderPipeline::new(id, shader, blend, WorldDepth::Tested)
            .textured(PipelineTexture::Sprite(sheet));
        if index < 2 {
            pipeline = pipeline.reads_buffer(BUFFER, (DATA_LEN * 4) as u32);
        }
        event.pipelines.push(pipeline.optional());
    }
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipelines anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    sky().pipelines = PIPELINES.map(|(id, _, sheet, _)| {
        let found = Identifier::parse(id)
            .ok()
            .and_then(|id| host.render_assets().render_pipeline(&id).ok());
        if found.is_none() {
            log::error!(
                "no pipeline {id} (its sheet is {sheet}): this part of the stars is not drawn"
            );
        }
        found
    });
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let sky = sky();
    let Some(shown) = sky.shown.as_ref().filter(|shown| !shown.is_empty()) else {
        return;
    };
    let eye = event.view.camera;
    let faces = shown.values().flat_map(|shown| shown.faces.iter().copied());
    let faces = seen(faces, eye, MOST_FACES);
    let [tunnel, field, sheen, glass] = sky.pipelines;
    let mut result = Ok(());
    if !faces.is_empty() {
        result = draw_stars(host, event, [tunnel, field], &faces);
    }
    for (pipeline, linked) in [(sheen, true), (glass, false)] {
        let panes = shown.values().filter_map(|shown| shown.glass);
        let panes: Vec<PipelineQuad> = panes
            .filter(|pane| pane.linked == linked && pane.face.seen_from(eye))
            .map(|pane| PipelineQuad::spanning(pane.face.corners, pane.light))
            .collect();
        if let Some(pipeline) = pipeline.filter(|_| !panes.is_empty()) {
            result = result.and_then(|()| event.draw.pipeline_quads(pipeline, &panes));
        }
    }
    // Refused only when other mods have used up the view's quads: the stars miss a frame.
    if let Err(error) = result {
        log::debug!("the stars are not drawn: {error:?}");
    }
}

/// `faces` with the first layer, then with those that glow over it.
fn draw_stars(
    host: &dyn ClientHost,
    event: &mut SubmitCustomGeometryEvent<'_>,
    [tunnel, field]: [Option<RenderPipelineRef>; 2],
    faces: &[Face],
) -> Result<(), PipelineDrawError> {
    let eye = event.view.camera;
    // The third row of the view matrix points out of the screen.
    let look = host
        .camera()
        .map_or([0.0; 3], |camera| [2, 6, 10].map(|part| -camera.view[part]));
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = now.map_or(0, |now| now.as_millis());
    let mut tints = LegacyRandom::new(TINT_SEED);
    let data = shader_data(eye, look, millis, || tints.next_float());
    let bytes: Vec<u8> = data.iter().flat_map(|part| part.to_le_bytes()).collect();

    for (pipeline, layers) in [(tunnel, TUNNEL_LAYERS), (field, FIELD_LAYERS)] {
        let Some(pipeline) = pipeline else {
            continue;
        };
        let quads: Vec<PipelineQuad> = faces
            .iter()
            .map(|face| PipelineQuad::new(face.corners, [layers; 4], axis_color(face.normal)))
            .collect();
        event.draw.write_pipeline_buffer(pipeline, 0, 0, &bytes)?;
        event.draw.pipeline_quads(pipeline, &quads)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirrors_look_is_read_from_its_state() {
        let look = |linked| {
            mirror_look(&format!(
                "thaumrust_3:magic_mirror[facing=west,linked={linked}]"
            ))
        };
        assert_eq!(look("true"), Some((Side::West, true)));
        assert_eq!(look("false"), Some((Side::West, false)));
        assert_eq!(mirror_look("minecraft:air"), None);
    }

    #[test]
    fn the_sheen_darkens_with_the_light() {
        assert_eq!(grey(15), 0xFFFF_FFFF);
        assert_eq!(grey(0), 0xFF0D_0D0D);
        assert!(grey(7) < grey(8));
    }
}
