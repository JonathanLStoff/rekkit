//! Draws the crystal clusters, the crystal core, its beams to the node, and the crystals in a capacitor. What they
//! look like at a moment is in `tc::render::crystals`; the runes on the pillars are the core's own (`crystal_core`).
//!
//! The clusters' still block models are for the items and the particles.

use super::crystal_capacitor::stored;
use super::crystal_core::SPINS;
use super::render_essentia::StillModel;
use crate::glue::aura_sync;
use crate::glue::client::ray_texture::RayTexture;
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use tc::crystal_cluster::{self, facing_from_name};
use tc::render::crystals::{
    BEAM_COLOR, BEAM_SIGHT, Beams, CUBE_SIZE, Draws, RAY_COLORS, RAY_SEED, beam_blades,
    capacitor_cubes, capacitor_tint, cluster_crystals, cluster_pose, cluster_seed, core_crystals,
    core_height, rays, seed,
};
use tc::{crystal_capacitor, crystal_core};

const CRYSTAL_SHEET: &str = "thaumrust_3:block/crystal";
const CUBE_SHEET: &str = "thaumrust_3:block/crystalcapacitor";

/// The two beams' pipelines, each with the sheet it samples (beam.png and beam1.png of the original).
const BEAMS: [(&str, &str); 2] = [
    ("thaumrust_3:core_beam", "thaumrust_3:block/beam"),
    ("thaumrust_3:core_beam_inner", "thaumrust_3:block/beam1"),
];
/// The sheet times the colour, without the texels of alpha 0.1 or less.
const BEAM_SHADER: &str = "thaumrust_3:runes";

/// The texture of the rays: a column that fades out downwards.
const GLOW: &str = "thaumrust_3:core_glow";
const GLOW_STEPS: u32 = 32;

pub fn register(r: &mut dyn Registrar) {
    let core = r.block_key(crystal_core::BLOCK);
    r.block_entity_part_on_block(core, CoreLook);
    let capacitor = r.block_key(crystal_capacitor::BLOCK);
    r.block_entity_part_on_block(capacitor, CapacitorLook);
    for (cluster, id) in crystal_cluster::BLOCKS.into_iter().enumerate() {
        let block = r.block_key(id);
        r.block_part(block, StillModel);
        r.block_entity_part_on_block(block, ClusterLook(cluster));
    }
}

struct Seeded(LegacyRandom);

impl Draws for Seeded {
    fn int(&mut self, bound: i32) -> i32 {
        self.0.next_int_bound(bound).unwrap_or(0)
    }
    fn float(&mut self) -> f32 {
        self.0.next_float()
    }
}

/// `ModelCrystal`: a box of one block, tilted to stand on a corner.
static CRYSTAL: LazyLock<ModelPart> = LazyLock::new(|| {
    let tilt = std::f32::consts::FRAC_1_SQRT_2;
    let pose = PartPose::offset_and_rotation(0.0, 32.0, 0.0, tilt, 0.0, tilt);
    boxed([-16.0, -16.0, 0.0], pose)
});

/// `ModelCube`: a box that fills the block.
static CUBE: LazyLock<ModelPart> =
    LazyLock::new(|| boxed([-8.0; 3], PartPose::offset(8.0, 8.0, 8.0)));

fn boxed(origin: [f32; 3], pose: PartPose) -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let cube = CubeListBuilder::create().add_box(origin, [16.0; 3]);
    mesh.add_or_replace_child(root, "box", cube, pose);
    LayerDefinition::create(mesh, 64, 32).bake_root()
}

/// A cluster, by its place in `BLOCKS`. Its crystals stay within the usual margin, and as in the original none is
/// drawn from more than 64 blocks away.
struct ClusterLook(usize);

#[mod_api::horizon_part]
impl BlockPart for ClusterLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for ClusterLook {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let states = host.block_states();
        let facing = event.state.property(&states, crystal_cluster::FACING);
        let Some(facing) = facing.ok().flatten().and_then(facing_from_name) else {
            return;
        };
        let draw = &mut *event.draw;
        let tick = draw.animation_time() as i32;
        let mut random = Seeded(LegacyRandom::new(cluster_seed(event.pos, self.0)));

        let (start, axis, degrees) = cluster_pose(facing);
        draw.translate(start);
        let axis = std::array::from_fn(|i| if i == axis { 1.0 } else { 0.0 });
        draw.rotate_about(axis, degrees, [0.0; 3]);
        for crystal in cluster_crystals(self.0, tick, &mut random) {
            let [y, x] = crystal.turns;
            draw.push();
            draw.rotate_about([0.0, 1.0, 0.0], y, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], x, [0.0; 3]);
            draw.scale(crystal.scale);
            draw.set_light(crystal.light);
            draw.model_part(&CRYSTAL, CRYSTAL_SHEET, crystal.tint);
            draw.pop();
        }
    }
}

struct CoreLook;

#[mod_api::horizon_part]
impl BlockPart for CoreLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for CoreLook {
    /// At full speed it stands a block higher, and its crystals reach out of the usual margin.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.0, -1.0, -1.0, 2.0, 3.5, 2.0];
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let spin = SPINS.get(event.pos).unwrap_or_default();
        let draw = &mut *event.draw;
        let tick = draw.animation_time() as i32;
        let mut random = Seeded(LegacyRandom::new(seed(event.pos)));

        draw.translate([0.5, core_height(&spin), 0.5]);
        for crystal in core_crystals(&spin, draw.partial(), tick, &mut random) {
            let [z, y, x] = crystal.turns;
            draw.push();
            draw.rotate_about([0.0, 0.0, 1.0], z, [0.0; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], y, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], x, [0.0; 3]);
            draw.translate([0.0, crystal.along, 0.0]);
            draw.scale(crystal.scale);
            draw.set_light(crystal.light);
            draw.model_part(&CRYSTAL, CRYSTAL_SHEET, crystal.tint);
            draw.pop();
        }

        if let Some(glow) = RAYS.render_type() {
            draw_rays(draw, glow, tick);
        }
    }
}

/// The original adds the rays to what is behind them; a block entity can only lay them over it.
fn draw_rays(draw: &mut dyn BlockEntityDrawContext, glow: RenderTypeRef, tick: i32) {
    draw.unlit(true);
    for ray in rays(tick, &mut Seeded(LegacyRandom::new(RAY_SEED))) {
        for (turn, degrees) in ray.turns.into_iter().enumerate() {
            let axis = std::array::from_fn(|i| if i == turn % 3 { 1.0 } else { 0.0 });
            draw.rotate_about(axis, degrees, [0.0; 3]);
        }
        for i in 0..3 {
            let corners = [[0.0; 3], ray.ends[i], ray.ends[(i + 1) % 3], [0.0; 3]];
            let uv = [[0.5, 0.0], [0.5, 1.0], [0.5, 1.0], [0.5, 0.0]];
            draw.textured_quad(glow, corners, uv, 0xFF_FFFF);
        }
    }
    draw.unlit(false);
}

struct CapacitorLook;

#[mod_api::horizon_part]
impl BlockPart for CapacitorLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for CapacitorLook {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let draw = &mut *event.draw;
        let tick = draw.animation_time() as i32;
        let tint = capacitor_tint(stored(&event.entity.nbt));
        let mut random = Seeded(LegacyRandom::new(seed(event.pos)));
        for cube in capacitor_cubes(event.pos, tick, &mut random) {
            draw.push();
            draw.translate(cube.corner);
            draw.scale([CUBE_SIZE; 3]);
            draw.set_light(cube.light);
            draw.model_part(&CUBE, CUBE_SHEET, tint);
            draw.pop();
        }
    }
}

// The glow of the core.

/// Made in `client_tick_post`.
pub static RAYS: RayTexture = RayTexture::new(GLOW, GLOW_STEPS, glow_pixels);

fn glow_pixels() -> Vec<u8> {
    let last = GLOW_STEPS - 1;
    let mix = |from: u8, to: u8, step: u32| {
        ((u32::from(from) * (last - step) + u32::from(to) * step) / last) as u8
    };
    let [root, end] = RAY_COLORS;
    (0..GLOW_STEPS)
        .flat_map(|step| {
            let [r, g, b] = std::array::from_fn(|i| mix(root[i], end[i], step));
            [r, g, b, mix(255, 0, step)]
        })
        .collect()
}

// The beams.

struct Shown {
    dimension: String,
    beams: Beams,
    pipelines: [Option<RenderPipelineRef>; 2],
}

fn shown() -> MutexGuard<'static, Shown> {
    static SHOWN: Mutex<Shown> = Mutex::new(Shown {
        dimension: String::new(),
        beams: Beams::new(),
        pipelines: [None; 2],
    });
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `client_tick_post`, when the cores have had their tick. Nothing moves while the game is paused.
pub fn client_tick(host: &dyn ClientHost) {
    let mut shown = shown();
    if host.local_player().is_none() {
        shown.beams.clear();
        return;
    }
    if host.is_paused() {
        return;
    }
    if shown.dimension != host.dimension() {
        shown.dimension = host.dimension().into();
        shown.beams.clear();
    }
    let cores = SPINS.working(|core| core.position(host).is_some());
    shown.beams.tick(&cores, |key| {
        let key = i32::try_from(key).ok()?;
        aura_sync::with_known(host, |known, _| {
            Some((known.drawn(key)?, known.get(key)?.level))
        })?
    });
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for (id, sheet) in BEAMS {
        let (Ok(id), Ok(shader), Ok(sheet)) = (
            Identifier::parse(id),
            Identifier::parse(BEAM_SHADER),
            Identifier::parse(sheet),
        ) else {
            continue;
        };
        let pipeline = RenderPipeline::new(id, shader, PipelineBlend::Additive, WorldDepth::Tested);
        let pipeline = pipeline.textured(PipelineTexture::Sprite(sheet));
        event.pipelines.push(pipeline.optional());
    }
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipelines anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    shown().pipelines = BEAMS.map(|(id, sheet)| {
        let found = Identifier::parse(id)
            .ok()
            .and_then(|id| host.render_assets().render_pipeline(&id).ok());
        if found.is_none() {
            log::error!("no pipeline {id} (its sheet is {sheet}): this beam is not drawn");
        }
        found
    });
}

/// `submit_custom_geometry`.
pub fn draw(event: &mut SubmitCustomGeometryEvent<'_>) {
    let shown = shown();
    let camera = event.view.camera;
    // The original turns them by the time of day, which only shifts where the turn starts.
    let time = event.view.game_time as f64 + f64::from(event.view.partial_tick);
    for (which, pipeline) in shown.pipelines.into_iter().enumerate() {
        let Some(pipeline) = pipeline else {
            continue;
        };
        let quads: Vec<PipelineQuad> = shown
            .beams
            .iter()
            .filter(|beam| {
                let away = (0..3).map(|i| (beam.from[i] - camera[i]).powi(2));
                away.sum::<f64>() <= BEAM_SIGHT * BEAM_SIGHT
            })
            .flat_map(|beam| beam_blades(beam.from, beam.to, beam.ends[which], time))
            .map(|blade| PipelineQuad::new(blade.corners, blade.uv, BEAM_COLOR))
            .collect();
        if quads.is_empty() {
            continue;
        }
        // Refused only when other mods have used up the view's quads: the beams miss a frame.
        if let Err(error) = event.draw.pipeline_quads(pipeline, &quads) {
            log::debug!("the core's beams are not drawn: {error:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glow_fades_from_white_to_clear_pink() {
        let pixels = glow_pixels();
        assert_eq!(pixels.len(), 4 * GLOW_STEPS as usize);
        assert_eq!(pixels[..4], [255; 4]);
        assert_eq!(pixels[pixels.len() - 4..], [255, 204, 255, 0]);
    }

    #[test]
    fn clusters_differ_by_place_and_flicker_in_time() {
        let look = |pos, tick| {
            let mut random = Seeded(LegacyRandom::new(cluster_seed(pos, 1)));
            cluster_crystals(1, tick, &mut random)
        };
        let shape = |pos, tick| look(pos, tick).map(|crystal| (crystal.turns, crystal.scale));
        let (here, beside) = ([10, 64, -20], [11, 64, -20]);
        assert_eq!(look(here, 7), look(here, 7));
        assert_ne!(shape(here, 7), shape(beside, 7));
        // Only the light changes with time.
        assert_eq!(shape(here, 0), shape(here, 9));
        let lights = |tick| look(here, tick).map(|crystal| crystal.light);
        assert_ne!(lights(0), lights(9));
    }

    #[test]
    fn the_draws_are_those_of_java() {
        // new Random(0): nextInt(10) is 0, and nextFloat first gives 0.73096776.
        assert_eq!(Seeded(LegacyRandom::new(0)).int(10), 0);
        assert_eq!(Seeded(LegacyRandom::new(0)).float(), 0.730_967_76);
    }
}
