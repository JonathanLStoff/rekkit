//! The dark bolts that fluxed aura nodes throw, for a player who wears the Goggles of Revealing
//! (`GUITicker#tickEnd`, `FXLightningBolt` type 5).

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use tc::client::nodes::KnownNodes;
use tc::render::lightning::Bolt;

use super::goggles_hud::worn;
use super::{glow, particles};
use crate::glue::aura_sync::with_known;

type Vec3 = [f64; 3];

/// How many fluxed nodes spark, near or far.
const MOST_NODES: usize = 10;
/// A node with this much flux throws a bolt every tick.
const FULL_FLUX: i32 = 1000;
/// How far a bolt goes along each axis, at most.
const REACH: f32 = 5.0;
/// How far a bolt's start is seen, on fancy graphics; the engine has no fast ones.
const SIGHT: f64 = 100.0;
const SPEED: i32 = 5;
const MULTIPLIER: f64 = 2.0;
const DURATION: i32 = 10;
/// The most quads of all bolts in one pass: with both passes, half of what the mods share in a view.
const MOST_QUADS: usize = 1024;
/// A bolt without its branches: its 128 segments and two caps.
const TRUNK: usize = 130;

/// The wide glow, then the black core over it: pipeline, sprite and colour. Unlike other bolts these cover what
/// is behind them instead of adding to it.
const PASSES: [(&str, &str, [f32; 3]); 2] = [
    (
        "thaumrust_3:node_bolt_glow",
        "thaumrust_3:block/bolt_glow",
        [0.6, 0.2, 0.6],
    ),
    (
        "thaumrust_3:node_bolt_core",
        "thaumrust_3:block/bolt_core",
        [0.0, 0.0, 0.0],
    ),
];
/// Its shader is the sprite in the colour of the quad, without the texels of alpha 0.1 or less.
const SHADER: &str = "thaumrust_3:runes";

static PIPELINES: Mutex<[Option<RenderPipelineRef>; 2]> = Mutex::new([None; 2]);
static FLYING: Mutex<Flying> = Mutex::new(Flying {
    dimension: String::new(),
    sparks: Vec::new(),
});

struct Flying {
    dimension: String,
    sparks: Vec<Bolt>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn spark([from, to]: [Vec3; 2], draw: &mut dyn FnMut() -> f32) -> Bolt {
    Bolt::new(from, to, SPEED, MULTIPLIER, DURATION, draw)
}

/// `client_tick_post`. Nothing moves while the game is paused.
pub fn client_tick(host: &dyn ClientHost) {
    if host.is_paused() {
        return;
    }
    {
        let mut flying = lock(&FLYING);
        if host.local_player().is_none() {
            flying.sparks.clear();
            return;
        }
        if flying.dimension != host.dimension() {
            flying.dimension = host.dimension().into();
            flying.sparks.clear();
        }
        flying.sparks.retain_mut(Bolt::tick);
    }
    if !worn(host) {
        return;
    }
    let thrown = with_known(host, |known, dimension| {
        throws(known, dimension, &mut particles::below, &mut draw_one)
    });
    for ends in thrown.unwrap_or_default() {
        if particles::in_sight(host, ends[0], SIGHT) {
            let spark = spark(ends, &mut draw_one);
            lock(&FLYING).sparks.push(spark);
        }
    }
}

fn draw_one() -> f32 {
    let [draw] = particles::draws();
    draw
}

/// Where the bolts of this tick start and end. `below` gives a number from 0 to one less than it is given,
/// `draw` one from 0 to 1.
fn throws(
    known: &mut KnownNodes,
    dimension: i32,
    below: &mut dyn FnMut(i32) -> i32,
    draw: &mut dyn FnMut() -> f32,
) -> Vec<[Vec3; 2]> {
    let fluxed = known.in_dimension(dimension).filter(|node| node.flux > 0);
    let fluxed: Vec<_> = fluxed
        .take(MOST_NODES)
        .map(|node| (node.key, i32::from(node.flux)))
        .collect();
    let mut thrown = Vec::new();
    for (key, flux) in fluxed {
        // The original moves the drawn node on here too, whether it throws or not.
        let Some(from) = known.ease(key, 1.0) else {
            continue;
        };
        if below(FULL_FLUX) < flux {
            let to = from.map(|at| at + (draw() - draw()) * REACH);
            thrown.push([from, to].map(|end| end.map(f64::from)));
        }
    }
    thrown
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for (id, sprite, _) in PASSES {
        let [Ok(id), Ok(shader), Ok(sprite)] = [id, SHADER, sprite].map(Identifier::parse) else {
            continue;
        };
        let blend = PipelineBlend::Translucent;
        let pipeline = RenderPipeline::new(id, shader, blend, WorldDepth::Tested);
        let pipeline = pipeline.textured(PipelineTexture::Sprite(sprite));
        event.pipelines.push(pipeline.optional());
    }
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipelines anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    let found = PASSES.map(|(id, ..)| {
        let parsed = Identifier::parse(id).ok()?;
        let pipeline = host.render_assets().render_pipeline(&parsed).ok();
        if pipeline.is_none() {
            log::error!("no pipeline {id}: it is not drawn");
        }
        pipeline
    });
    *lock(&PIPELINES) = found;
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let flying = lock(&FLYING);
    if flying.sparks.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let [_, _, look] = glow::axes(&camera);
    let (eye, partial) = (event.view.camera, event.view.partial_tick);
    let share = share(flying.sparks.len());
    let mut passes = [Vec::new(), Vec::new()];
    for spark in &flying.sparks {
        let alphas = spark.alphas();
        // The brightest come first: a bolt over its share loses its faintest branches.
        for strip in spark.strips(partial, eye, look).iter().take(share) {
            for (pass, quads) in passes.iter_mut().enumerate() {
                let color = glow::argb(alphas[pass] * strip.light, PASSES[pass].2);
                quads.push(PipelineQuad::new(strip.corners, strip.uv, color));
            }
        }
    }
    let pipelines = *lock(&PIPELINES);
    for (pipeline, quads) in pipelines.into_iter().zip(&mut passes) {
        quads.truncate(MOST_QUADS);
        let Some(pipeline) = pipeline.filter(|_| !quads.is_empty()) else {
            continue;
        };
        // Refused only when other mods have used up the view's quads: it misses a frame.
        if let Err(error) = event.draw.pipeline_quads(pipeline, quads) {
            log::debug!("a node's bolts are not drawn: {error:?}");
        }
    }
}

/// How many quads each of so many bolts may have in a pass.
fn share(bolts: usize) -> usize {
    (MOST_QUADS / bolts.max(1)).max(TRUNK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::client::nodes::KnownNode;

    fn known(fluxes: &[i16]) -> KnownNodes {
        let mut known = KnownNodes::new();
        known.track_world(Some(0));
        for (key, &flux) in (0..).zip(fluxes) {
            known.update(KnownNode {
                key,
                pos: [key as f32, 64.0, 0.0],
                dimension: 0,
                level: 100,
                base_level: 100,
                flux,
                locked: false,
                kind: 0,
            });
        }
        known
    }

    /// How many bolts fly when the draw for the chance is `rolled`.
    fn count(fluxes: &[i16], dimension: i32, rolled: i32) -> usize {
        let mut below = |bound| {
            assert_eq!(bound, 1000);
            rolled
        };
        throws(&mut known(fluxes), dimension, &mut below, &mut || 0.5).len()
    }

    #[test]
    fn the_chance_is_the_flux_in_a_thousand() {
        assert_eq!(count(&[1], 0, 0), 1);
        assert_eq!(count(&[1], 0, 1), 0);
        assert_eq!(count(&[300], 0, 299), 1);
        assert_eq!(count(&[300], 0, 300), 0);
        assert_eq!(count(&[1000], 0, 999), 1);
    }

    #[test]
    fn ten_fluxed_nodes_of_this_dimension_at_most() {
        assert_eq!(count(&[0, 0], 0, 0), 0);
        assert_eq!(count(&[5; 12], 0, 0), 10);
        assert_eq!(count(&[5; 12], -1, 0), 0);
        // Those without flux do not count.
        let mut fluxes = [0; 14];
        fluxes[11..].fill(5);
        assert_eq!(count(&fluxes, 0, 0), 3);
    }

    #[test]
    fn a_bolt_goes_from_the_drawn_node_up_to_five_blocks_along_each_axis() {
        let mut known = known(&[1000]);
        known.ease(0, 1.0);
        let moved = KnownNode {
            pos: [50.0, 64.0, 0.0],
            ..*known.get(0).unwrap()
        };
        known.update(moved);
        let mut draws = [1.0, 0.0, 0.0, 1.0, 0.75, 0.25].into_iter();
        let mut draw = || draws.next().unwrap();
        let thrown = throws(&mut known, 0, &mut |_| 0, &mut draw);
        assert_eq!(thrown, [[[1.0, 64.0, 0.0], [6.0, 59.0, 2.5]]]);
    }

    /// The ticks a bolt of `long` blocks is there.
    fn ticks(long: f64, drawn: f32) -> usize {
        let mut spark = spark([[0.0; 3], [long, 0.0, 0.0]], &mut || drawn);
        1 + (0..100).take_while(|_| spark.tick()).count()
    }

    #[test]
    fn it_grows_five_thirds_of_a_block_a_tick_and_ends_at_an_age_of_five_to_fourteen() {
        assert_eq!(ticks(0.0, 0.0), 1);
        assert_eq!(ticks(0.0, 1.0), 3);
        assert_eq!(ticks(5.0, 0.0), 4);
        assert_eq!(ticks(5.0, 1.0), 6);
    }

    #[test]
    fn it_fades_only_once_it_has_arrived() {
        let mut spark = spark([[0.0; 3], [5.0, 0.0, 0.0]], &mut || 0.5);
        assert_eq!(spark.alphas(), [0.4, 1.0]);
        for _ in 0..3 {
            assert!(spark.tick());
        }
        assert_eq!(spark.alphas(), [0.4, 1.0]);
        assert!(spark.tick());
        assert_eq!(spark.alphas(), [0.2, 0.75]);
        let whole = spark.strips(0.0, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]);
        assert!(whole.len() >= TRUNK);
        assert!(!spark.tick());
    }

    #[test]
    fn many_bolts_share_the_quads_but_keep_their_trunk() {
        assert_eq!(share(1), MOST_QUADS);
        assert_eq!(share(4), 256);
        assert_eq!(share(40), TRUNK);
    }
}
