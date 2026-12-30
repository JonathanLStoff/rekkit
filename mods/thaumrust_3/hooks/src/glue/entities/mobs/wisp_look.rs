//! The wisp on the client: its glow in the colour of its aspect (`RenderWisp`), the wisps it trails and its bursts.
//!
//! The glow is added to what is behind it, which an entity renderer cannot do. The renderer only takes the
//! template's model away and notes how the wisp looks; `draw` draws it into the world.

use super::wisp::{TYPE, WISP};
use crate::glue::client::glow::{self, Glow};
use crate::glue::client::{particle_block, particle_light, particles};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use tc::aspects::aspect::Aspect;

/// How far around the viewer they are drawn.
const RANGE: f64 = 64.0;
const BURST: f32 = 1.2;
const FRAMES: i32 = 16;

static SHEET: Glow = Glow::new("thaumrust_3:wisp", "thaumrust_3:block/wisp");
/// Cells 24 to 39 of the original's `particles.png`.
static CORE: Glow = Glow::new("thaumrust_3:wisp_core", "thaumrust_3:block/wisp_core");
static MYCELIUM: OnceLock<ParticleKey> = OnceLock::new();

pub(super) fn register(r: &mut dyn Registrar) {
    let _ = MYCELIUM.set(r.particle_key("minecraft:mycelium"));
}

/// One the client has.
#[derive(Clone, Copy, Debug)]
struct Shown {
    /// Its feet, a tick ago and now.
    before: [f64; 3],
    now: [f64; 3],
    aspect: Aspect,
    age: f32,
    hurt: bool,
    dead: bool,
}

impl Shown {
    fn new(at: [f64; 3], aspect: Aspect) -> Self {
        Self {
            before: at,
            now: at,
            aspect,
            age: 0.0,
            hurt: false,
            dead: false,
        }
    }

    fn at(&self, partial: f32) -> [f64; 3] {
        let part = f64::from(partial);
        [0, 1, 2].map(|i| self.before[i] + (self.now[i] - self.before[i]) * part)
    }
}

fn shown() -> MutexGuard<'static, BTreeMap<u32, Shown>> {
    static SHOWN: Mutex<BTreeMap<u32, Shown>> = Mutex::new(BTreeMap::new());
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `client_tick_post`: where each is, what it trails, and the burst when it comes and when it dies.
pub fn client_tick(host: &mut dyn ClientHost) {
    if host.is_paused() {
        return;
    }
    let viewer = host.local_player().map(|player| player.entity());
    let Some((level, eye)) = viewer.and_then(|v| Some((v.level(host)?, v.position(host)?))) else {
        shown().clear();
        return;
    };
    let from = eye.map(|v| v - RANGE);
    let to = eye.map(|v| v + RANGE);
    let mut found = level.entities_in(host, from, to).unwrap_or_default();
    found.retain(|entity| {
        let kind = entity.kind(host);
        kind.is_some_and(|kind| kind.id(host) == WISP)
    });
    // The dead ones may be missing there.
    let old = std::mem::take(&mut *shown());
    for id in old.keys() {
        if let Some(entity) = host.entity(*id)
            && !found.contains(&entity)
        {
            found.push(entity);
        }
    }
    let mut new = BTreeMap::new();
    let mut bursts = Vec::new();
    for entity in found {
        let Some(at) = entity.position(host) else {
            continue;
        };
        let aspect = TYPE.get_existing(host, Holder::Entity(entity.id()));
        let aspect = aspect.ok().flatten().unwrap_or(Aspect::Flux);
        let dead = entity.is_alive(host) == Some(false);
        let known = old.get(&entity.id()).copied();
        if known.is_none() || dead && !known.is_some_and(|known| known.dead) {
            bursts.push(at);
        }
        let last = known.unwrap_or(Shown::new(at, aspect));
        let next = Shown {
            before: last.now,
            now: at,
            aspect,
            dead,
            ..last
        };
        new.insert(entity.id(), next);
    }
    let trails: Vec<_> = new
        .values()
        .filter(|wisp| !wisp.dead)
        .map(|wisp| (wisp.now, wisp.aspect))
        .collect();
    *shown() = new;
    for at in bursts {
        particle_block::burst(host, at, BURST);
    }
    for (at, aspect) in trails {
        if particles::below(2) == 0 {
            let off: [f32; 6] = particles::draws();
            let place = [0, 1, 2].map(|i| at[i] + f64::from(off[i] - off[i + 3]) * 0.7);
            particle_light::colored_wisp(host, place, 0.1, rgb(aspect));
        }
    }
}

fn rgb(aspect: Aspect) -> [f32; 3] {
    [16, 8, 0].map(|shift| (aspect.color() >> shift & 0xFF) as f32 / 255.0)
}

/// Its colour; red with a touch of its own when it was just hurt.
fn color(aspect: Aspect, hurt: bool) -> [f32; 3] {
    let [r, g, b] = rgb(aspect);
    if hurt {
        [1.0, g * 0.85, b * 0.85]
    } else {
        [r, g, b]
    }
}

/// `register_entity_renderers`.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(WISP.into(), Arc::new(Look));
}

struct Look;

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        _: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        if let Some(wisp) = shown().get_mut(&entity.id)
            && let Some(living) = &entity.living
        {
            wisp.age = entity.age;
            wisp.hurt = living.has_red_overlay;
        }
        Ok(())
    }
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    SHEET.pipelines(event);
    CORE.pipelines(event);
}

/// `client_setup` and `client_resources_reloaded`.
pub fn resources_loaded(host: &dyn ClientHost) {
    SHEET.resources_loaded(host);
    CORE.resources_loaded(host);
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let shown = shown();
    if shown.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let [right, up, _] = glow::axes(&camera);
    let partial = event.view.partial_tick;
    let mut glows = Vec::new();
    let mut cores = Vec::new();
    for wisp in shown.values().filter(|wisp| !wisp.dead) {
        let quad = |half: f64, rgb, uv| {
            let at = wisp.at(partial);
            let corners = [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]]
                .map(|[x, y]| [0, 1, 2].map(|i| at[i] + (right[i] * x + up[i] * y) * half));
            let mut quad = PipelineQuad::spanning(corners, glow::argb(1.0, rgb));
            quad.uv = uv;
            quad
        };
        let frame = wisp.age as i32 % FRAMES;
        glows.push(quad(1.0, color(wisp.aspect, wisp.hurt), cell(frame, 4)));
        let half = 0.4 + f64::from((wisp.age / 10.0).sin()) * 0.1;
        cores.push(quad(half, [1.0; 3], cell(frame, 8)));
    }
    SHEET.draw(event, &glows);
    CORE.draw(event, &cores);
}

/// The corners of one of a sheet's frames, `wide` of them in a row.
pub fn cell(frame: i32, wide: i32) -> [[f32; 2]; 4] {
    let size = [1.0 / wide as f32, wide as f32 / FRAMES as f32];
    let [u, v] = [
        (frame % wide) as f32 * size[0],
        (frame / wide) as f32 * size[1],
    ];
    let [u1, v1] = [u + size[0] * 0.999, v + size[1] * 0.999];
    [[u, v], [u, v1], [u1, v1], [u1, v]]
}

/// Whether `at` is about a wisp, as far out as the template's wings reach.
fn beside(at: [f64; 3]) -> bool {
    shown().values().any(|wisp| {
        let [x, y, z] = [0, 1, 2].map(|i| at[i] - wisp.now[i]);
        x.hypot(z) < 2.0 && (-1.0..2.5).contains(&y)
    })
}

/// `client_particle_added`: the dust off the template's wings.
pub fn hides_particle(event: &ClientParticleAddedEvent<'_>) -> bool {
    MYCELIUM.get() == Some(&event.options.ty)
        && event.velocity == [0.0; 3]
        && beside(event.position)
}

/// `play_sound`: the beat of the template's wings.
pub fn hush(event: &mut PlaySoundEvent<'_>) {
    let flaps = event.sound.as_ref().is_some_and(|sound| {
        event.starting
            && sound.identifier.as_str() == "minecraft:entity.phantom.flap"
            && beside(sound.position)
    });
    if flaps {
        *event.sound = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glows_in_the_colour_of_its_aspect() {
        assert_eq!(glow::argb(1.0, color(Aspect::Fire, false)), 0xFFFF_5A01);
        assert_eq!(color(Aspect::Water, true)[0], 1.0);
    }

    #[test]
    fn the_sheets_have_sixteen_frames_each() {
        assert_eq!(cell(5, 4)[0], [0.25, 0.25]);
        assert_eq!(cell(15, 4)[0], [0.75, 0.75]);
        assert_eq!(cell(9, 8)[0], [0.125, 0.5]);
        assert!(cell(15, 8)[2].iter().all(|v| *v < 1.0));
    }

    #[test]
    fn it_moves_smoothly_between_two_ticks() {
        let mut wisp = Shown::new([1.0, 2.0, 3.0], Aspect::Flux);
        wisp.now = [2.0, 2.0, 1.0];
        assert_eq!(wisp.at(0.5), [1.5, 2.0, 2.0]);
    }
}
