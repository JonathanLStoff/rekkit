use super::glow::{self, Glow};
use super::particles;
use crate::glue::net_effects;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::render::lightning::{Bolt, DURATION};

const SIGHT: f64 = 100.0;

const MOST_QUADS: usize = 1024;

const WISP_SPEED: i32 = 4;
const WISP_MULTIPLIER: f64 = 0.4;

static GLOW: Glow = Glow::new("thaumrust_3:bolt_glow", "thaumrust_3:block/bolt_glow");
static CORE: Glow = Glow::new("thaumrust_3:bolt_core", "thaumrust_3:block/bolt_core");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub glow: [f32; 3],
    pub core: [f32; 3],
}

pub const VIOLET: Colors = Colors {
    glow: [0.6, 0.3, 0.6],
    core: [1.0, 0.6, 1.0],
};

struct Flying {
    dimension: String,
    bolts: Vec<(Bolt, Colors)>,
}

fn flying() -> MutexGuard<'static, Flying> {
    static FLYING: Mutex<Flying> = Mutex::new(Flying {
        dimension: String::new(),
        bolts: Vec::new(),
    });
    FLYING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn add(
    host: &dyn ClientHost,
    from: [f64; 3],
    to: [f64; 3],
    speed: i32,
    multiplier: f64,
    colors: Colors,
) {
    if !particles::in_sight(host, from, SIGHT) {
        return;
    }
    let mut draw = || {
        let [draw] = particles::draws();
        draw
    };
    let bolt = Bolt::new(from, to, speed, multiplier, DURATION, &mut draw);
    let mut flying = flying();
    if flying.dimension != host.dimension() {
        flying.dimension = host.dimension().into();
        flying.bolts.clear();
    }
    flying.bolts.push((bolt, colors));
}

pub fn client_tick(host: &dyn ClientHost) {
    if host.is_paused() {
        return;
    }
    let mut flying = flying();
    if host.local_player().is_none() || flying.dimension != host.dimension() {
        flying.bolts.clear();
    }
    flying.bolts.retain_mut(|(bolt, _)| bolt.tick());
    drop(flying);
    for zap in net_effects::take_zaps() {
        add(host, zap.from, zap.to, WISP_SPEED, WISP_MULTIPLIER, VIOLET);
    }
}

pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    GLOW.pipelines(event);
    CORE.pipelines(event);
}

pub fn resources_loaded(host: &dyn ClientHost) {
    GLOW.resources_loaded(host);
    CORE.resources_loaded(host);
}

pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let flying = flying();
    if flying.bolts.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let [_, _, look] = glow::axes(&camera);
    let (eye, partial) = (event.view.camera, event.view.partial_tick);
    let mut glows = Vec::new();
    let mut cores = Vec::new();
    for (bolt, colors) in &flying.bolts {
        let [glow, core] = bolt.alphas();
        for strip in bolt.strips(partial, eye, look) {
            let quad = |alpha: f32, rgb| {
                let color = glow::argb(alpha * strip.light, rgb);
                let mut quad = PipelineQuad::spanning(strip.corners, color);
                quad.uv = strip.uv;
                quad
            };
            glows.push(quad(glow, colors.glow));
            cores.push(quad(core, colors.core));
        }
    }
    glows.truncate(MOST_QUADS);
    cores.truncate(MOST_QUADS);
    GLOW.draw(event, &glows);
    CORE.draw(event, &cores);
}
