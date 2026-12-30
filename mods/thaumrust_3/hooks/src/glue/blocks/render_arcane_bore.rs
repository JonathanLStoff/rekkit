//! Draws the arcane bore: its stand, the head that swings and follows what it digs, the emitter, and the two beams
//! with their flash. How it looks at a moment is in `tc::render::arcane_bore`.
//!
//! The bore is drawn whole: its still block models are for the item and the particles.

use super::arcane_bore::RUNNING;
use super::arcane_bore_dig::side_named;
use super::render_devices::model;
use crate::glue::client::glow::{self, Glow};
use crate::glue::entities::mobs::wisp_look;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use tc::arcane_bore::{BLOCK, FACING, HUNG, WAND};
use tc::render::arcane_bore::{
    BEAM_SIGHT, BEAMS, EMITTER, FLASH_ALPHA, Head, JAR, JAR_SHEET, NOZZLE, SHEET, STAND, Sight,
    VORTICES, vortex_spin,
};

const BORE: &str = "thaumrust_3:block/bore";
const VORTEX: &str = "thaumrust_3:block/vortex";
const JAR_SPRITE: &str = "thaumrust_3:block/jar";
/// Block light 12.5, as the engine packs it: 16 times the block's in the second byte.
const VORTEX_LIGHT: u32 = 200 << 8;
const WHITE: u32 = 0xFF_FFFF;

/// The beams in the order of [`BEAMS`], and the flash where they hit.
static BEAM_GLOWS: [Glow; 2] = [
    Glow::new("thaumrust_3:bore_beam", "thaumrust_3:block/beam1"),
    Glow::new("thaumrust_3:bore_beam_inner", "thaumrust_3:block/beam2"),
];
static FLASH: Glow = Glow::new("thaumrust_3:bore_flash", "thaumrust_3:block/wisp_core");

/// The heads of the bores the client has, by place.
static HEADS: Mutex<BTreeMap<[i32; 3], (BlockEntityRef, Head)>> = Mutex::new(BTreeMap::new());

fn heads() -> MutexGuard<'static, BTreeMap<[i32; 3], (BlockEntityRef, Head)>> {
    HEADS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    // By its type: the client's tick is not asked by block.
    let bore = r.block_entity_type_key(BLOCK);
    if let Err(error) = r.block_entity_part(&bore, BoreLook) {
        log::error!("arcane bores are not drawn: {error:?}");
    }
}

/// The client hears that the bore at `at` begins to dig a block.
pub fn aimed(at: [i32; 3], dig: [i8; 3]) {
    if let Some((_, head)) = heads().get_mut(&at) {
        head.dig(std::array::from_fn(|i| at[i] + i32::from(dig[i])));
    }
}

/// What a bore's head sees of the client's world.
struct World<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
}

impl Sight for World<'_> {
    fn hardness(&self, pos: [i32; 3]) -> Option<f32> {
        let state = self.level.block_state(self.host, pos)?;
        let states = self.host.block_states();
        // The original has no block at all where there is air.
        if states.is_air(state) == Some(true) {
            return None;
        }
        states.destroy_speed(state)
    }

    fn hit(&self, from: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]> {
        let hit = self
            .level
            .clip(self.host, from, to, ClipBlock::Collider, ClipFluid::None)?;
        (!hit.miss).then_some(hit.location)
    }

    fn near(&self, at: [f64; 3]) -> bool {
        let player = self.host.local_player();
        let feet = player.and_then(|player| player.entity().position(self.host));
        feet.is_some_and(|feet| {
            let away: f64 = (0..3).map(|i| (feet[i] - at[i]).powi(2)).sum();
            away <= BEAM_SIGHT * BEAM_SIGHT
        })
    }
}

struct Models {
    stand: ModelPart,
    nozzle: ModelPart,
    emitter: ModelPart,
    jar: ModelPart,
}

static MODELS: LazyLock<Models> = LazyLock::new(|| Models {
    stand: model(SHEET, &STAND),
    nozzle: model(SHEET, &NOZZLE),
    emitter: model(SHEET, &EMITTER),
    jar: model(JAR_SHEET, &JAR),
});

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];
const HERE: [f32; 3] = [0.0; 3];

struct BoreLook;

#[mod_api::horizon_part]
impl BlockPart for BoreLook {
    /// The still models would stay where the head has swung from.
    fn block_render_visibility(&self, _: &dyn ClientHost, event: &mut BlockRenderVisibilityEvent) {
        event.hidden = true;
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BoreLook {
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
        let (host, pos, entity) = (&*host, event.pos, event.block_entity);
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let facing = level.block_property(host, pos, FACING);
        let Some(facing) = side_named(facing.as_deref()) else {
            return;
        };
        let sent = entity.data(host);
        let running = sent.and_then(|nbt| nbt.get(&RUNNING.into()).cloned());
        let running = matches!(running, Some(Tag::Byte(1)));
        let mut heads = heads();
        let known = heads
            .entry(pos)
            .or_insert_with(|| (entity, Head::new(facing)));
        // Another bore in the same place.
        if known.0 != entity {
            *known = (entity, Head::new(facing));
        }
        known.1.tick(pos, facing, running, &World { host, level });
    }

    /// The emitter reaches a block out of the bore.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.0, -1.0, -1.0, 2.0, 2.0, 2.0];
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        let property = |key| property(&state, key);
        let hung = property(HUNG) == Some("true");
        let wand = property(WAND) == Some("true");
        let draw = &mut *event.draw;
        let (turns, emitter) = {
            let heads = heads();
            match heads.get(&event.pos) {
                Some((_, head)) => (head.turns(draw.partial()), head.emitter()),
                // Not yet ticked: it still points up.
                None => {
                    let facing = side_named(property(FACING));
                    let facing = facing.unwrap_or(rekkit_core::side::Direction::Up);
                    (Head::new(facing).turns(0.0), 0.0)
                }
            }
        };
        let [turn, tilt] = turns;
        let models = &*MODELS;

        draw.translate([0.5; 3]);
        draw.rotate_about(Y, turn, HERE);
        draw.push();
        if hung {
            draw.rotate_about(Z, 180.0, HERE);
        }
        draw.translate([0.0, -0.5, 0.0]);
        draw.model_part(&models.stand, BORE, WHITE);
        draw.pop();

        draw.rotate_about(Z, tilt, HERE);
        draw.push();
        draw.rotate_about(Z, 90.0, HERE);
        draw.translate([0.0, -0.5, 0.0]);
        draw.model_part(&models.nozzle, BORE, WHITE);
        draw.pop();
        if wand {
            draw.push();
            draw.rotate_about(Y, emitter, HERE);
            draw.translate([0.0, 0.5, 0.0]);
            draw.model_part(&models.emitter, BORE, WHITE);
            draw.pop();
        }
        draw_vortices(draw);
        draw.push();
        draw.rotate_about(Z, 180.0, HERE);
        draw.translate([0.0, 0.3, 0.0]);
        draw.scale([0.6; 3]);
        draw.model_part(&models.jar, JAR_SPRITE, WHITE);
        draw.pop();
    }
}

/// The three discs at the back of the head, the farthest from its back first: they blend in the order drawn.
/// The original draws the last two at 0.8 of their alpha; `quad` has no alpha of its own.
fn draw_vortices(draw: &mut dyn BlockEntityDrawContext) {
    let time = draw.animation_time();
    let around = draw.light();
    draw.set_light(VORTEX_LIGHT);
    for vortex in &VORTICES {
        draw.push();
        draw.translate([0.0, -vortex.back, 0.0]);
        draw.rotate_about(X, -90.0, HERE);
        draw.rotate_about(Z, vortex_spin(vortex, time), HERE);
        draw.rotate_about(Y, vortex.tilt, HERE);
        draw.scale([vortex.size; 3]);
        let corners = [[0.5, 0.5], [0.5, -0.5], [-0.5, -0.5], [-0.5, 0.5]];
        let corners = corners.map(|[x, y]| [x, y, 0.0]);
        draw.quad(VORTEX, corners, [0.0, 0.0, 16.0, 16.0], WHITE);
        draw.pop();
    }
    draw.set_light(around);
}

/// A property in a state's name, `block[key=value,..]`.
fn property<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    let (_, list) = state.trim_end_matches(']').split_once('[')?;
    let mut pairs = list.split(',').filter_map(|pair| pair.split_once('='));
    pairs.find(|(name, _)| *name == key).map(|(_, value)| value)
}

/// `client_tick_post`: forgets the bores that are gone.
pub fn client_tick(host: &dyn ClientHost) {
    let mut heads = heads();
    if host.local_player().is_none() {
        heads.clear();
    }
    heads.retain(|_, (entity, _)| entity.position(host).is_some());
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for glow in BEAM_GLOWS.iter().chain([&FLASH]) {
        glow.pipelines(event);
    }
}

/// `client_setup` and `client_resources_reloaded`.
pub fn resources_loaded(host: &dyn ClientHost) {
    for glow in BEAM_GLOWS.iter().chain([&FLASH]) {
        glow.resources_loaded(host);
    }
}

/// `submit_custom_geometry`: the beams of every bore.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let heads = heads();
    let beams = heads.iter();
    let beams = beams.filter_map(|(pos, (_, head))| Some((*pos, head.beam()?)));
    let beams: Vec<_> = beams.collect();
    if beams.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let [right, up, _] = glow::axes(&camera);
    let partial = event.view.partial_tick;
    // The original turns them by the time of day, which only shifts where the turn starts.
    let time = event.view.game_time as f64 + f64::from(partial);
    let mut flashes = Vec::new();
    for (glow, (rgb, way)) in BEAM_GLOWS.iter().zip(BEAMS) {
        let mut quads = Vec::new();
        for (pos, beam) in &beams {
            let color = glow::argb(beam.alpha(), rgb);
            let blades = beam.blades(*pos, way, time, partial);
            quads.extend(blades.map(|blade| PipelineQuad::new(blade.corners, blade.uv, color)));
            if let Some((at, half, frame)) = beam.flash() {
                let corners = [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]]
                    .map(|[x, y]| [0, 1, 2].map(|i| at[i] + (right[i] * x + up[i] * y) * half));
                let color = glow::argb(FLASH_ALPHA, rgb);
                flashes.push(PipelineQuad::new(corners, wisp_look::cell(frame, 8), color));
            }
        }
        glow.draw(event, &quads);
    }
    FLASH.draw(event, &flashes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_names_its_properties() {
        let state = "thaumrust_3:arcane_bore[facing=north,hung=false,wand=true]";
        assert_eq!(property(state, FACING), Some("north"));
        assert_eq!(property(state, HUNG), Some("false"));
        assert_eq!(property(state, WAND), Some("true"));
        assert_eq!(property(state, "and"), None);
        assert_eq!(property("minecraft:air", FACING), None);
    }

    #[test]
    fn the_models_have_all_their_parts() {
        let mut emitter = MODELS.emitter.clone();
        for (name, _) in EMITTER {
            assert!(emitter.get_child_mut(name).is_some(), "{name}");
        }
        let mut stand = MODELS.stand.clone();
        for (name, _) in STAND {
            assert!(stand.get_child_mut(name).is_some(), "{name}");
        }
    }
}
