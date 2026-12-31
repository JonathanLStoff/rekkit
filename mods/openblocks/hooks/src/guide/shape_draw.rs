//! Draws the guides' shapes; `ox::guide::shape_draw` says how. A guide is looked at as its block
//! entity is submitted, and all of them are drawn together before creatures and see-through blocks,
//! and once more after them where a creature is.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::guide::block_entity::{Guide, shows};
use ox::guide::block_model::Orientation;
use ox::guide::shape_draw::{
    Bits, Room, Slab, Thing, is_before, is_blended, on_the_way, points, scales, slabs, whole,
};

const PIPELINE: &str = "openblocks:guide";
const MARKER: &str = "openblocks:block/guide";
/// Vectors of a slab in the shader's first buffer.
const VECTORS: usize = 5;
const MOST_SLABS: usize = 1024;
/// Creatures and the like that get the light of the boxes before them.
const MOST_THINGS: usize = 64;
/// How far from the eye they are looked for, creatures and blocks.
const AWAY: [f64; 2] = [96.0, 48.0];
/// What a creature's model may reach past its box, and what it moves in a tick.
const PAST: f64 = 0.5;
/// The most see-through blocks before or behind them that the shader hears of.
const MOST_BLENDED: usize = 64;
/// Words of all shapes together, 8 MiB: 30 of the largest at the default limit, three at the
/// highest one.
const WORDS: u32 = 2 << 20;
/// Pictures after which a guide nobody saw is forgotten.
const FORGOTTEN: u64 = 600;

/// A shape as the graphics card gets it.
struct Made {
    id: u64,
    bits: Bits,
}

struct Known {
    guide: Guide,
    stands: Orientation,
    shape: Option<Arc<Made>>,
    /// The one before, which shrinks as this one grows.
    before: Option<Arc<Made>>,
    /// The client's tick of the last change.
    changed: u64,
    /// The last picture it was in.
    seen: u64,
}

#[derive(Default)]
struct Shapes {
    ticks: u64,
    pictures: u64,
    /// How many shapes were made, and so the newest one's number.
    made: u64,
    known: HashMap<[i32; 3], Known>,
    /// Those the next picture shows.
    shown: Vec<[i32; 3]>,
    room: Room,
    /// The first word of each shape the card has, by its number.
    at: HashMap<u64, u32>,
    /// The boxes of creatures and the like behind a shape, and the tick they are of.
    things: Vec<Thing>,
    /// The see-through blocks on the way to them and on to the shape's end.
    blended: Vec<[i32; 3]>,
    things_of: Option<u64>,
    /// The quads that are drawn after the creatures.
    later: Vec<PipelineQuad>,
}

static SHAPES: LazyLock<Mutex<Shapes>> = LazyLock::new(Mutex::default);
static LOOK: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_render_pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let (Ok(id), Ok(marker)) = (Identifier::parse(PIPELINE), Identifier::parse(MARKER)) else {
        return;
    };
    let (blend, depth) = (PipelineBlend::Additive, WorldDepth::Tested);
    event.pipelines.push(
        RenderPipeline::new(id.clone(), id, blend, depth)
            .textured(PipelineTexture::Sprite(marker))
            .reads_scene_depth()
            .reads_buffer(
                "slabs",
                ((MOST_SLABS * VECTORS + MOST_THINGS * 2 + MOST_BLENDED) * 16) as u32,
            )
            .reads_buffer("cells", WORDS * 4),
    );
}

/// At the start and after each reload, which makes the old one useless.
pub fn resources_loaded(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let found = Identifier::parse(PIPELINE).map(|id| assets.render_pipeline(&id));
    *lock(&LOOK) = match found {
        Ok(Ok(pipeline)) => Some(pipeline),
        other => {
            log::warn!("the guides show no shape: {other:?}");
            None
        }
    };
}

pub fn left_the_world() {
    let mut shapes = lock(&SHAPES);
    *shapes = Shapes {
        made: shapes.made,
        ..Shapes::default()
    };
}

pub fn client_tick_post() {
    lock(&SHAPES).ticks += 1;
}

/// A guide in view: its shape is made again when it is not the one known.
pub fn saw(pos: [i32; 3], guide: Guide, stands: Orientation, builder: bool, active: bool) {
    let mut shapes = lock(&SHAPES);
    let (ticks, pictures) = (shapes.ticks, shapes.pictures);
    let known = shapes.known.remove(&pos);
    let same_shape = |k: &Known| guide.same_shape(&k.guide);
    let known = match known {
        Some(known) if same_shape(&known) && known.stands == stands => Known {
            guide,
            seen: pictures,
            ..known
        },
        old => {
            shapes.made += 1;
            let id = shapes.made;
            let bits = Bits::of(&guide.cells(stands, builder));
            // Only another size or shape grows; a turned one is there at once.
            let (before, changed) = match old {
                Some(old) if same_shape(&old) => (None, old.changed),
                Some(old) => (old.shape, ticks),
                None => (None, ticks),
            };
            Known {
                guide,
                stands,
                shape: bits.map(|bits| Arc::new(Made { id, bits })),
                before,
                changed,
                seen: pictures,
            }
        }
    };
    shapes.known.insert(pos, known);
    if shows(settings().guide.redstone_sensitivity, active) {
        shapes.shown.push(pos);
    }
}

/// A shape in this picture, its scale and its colour.
type Wanted = ([i32; 3], Arc<Made>, f32, u32);

impl Shapes {
    fn wanted(&mut self) -> Vec<Wanted> {
        let mut wanted = Vec::new();
        for pos in std::mem::take(&mut self.shown) {
            let Some(known) = self.known.get_mut(&pos) else {
                continue;
            };
            let [new, old] = scales(self.ticks - known.changed);
            if old == 0.0 {
                known.before = None;
            }
            for (shape, scale) in [(&known.shape, new), (&known.before, old)] {
                if let Some(shape) = shape.as_ref().filter(|_| scale > 0.0) {
                    wanted.push((pos, shape.clone(), scale, known.guide.colour));
                }
            }
        }
        wanted
    }

    /// Where the card has this shape's words; it is given them the first time.
    fn hand_over(
        &mut self,
        draw: &mut dyn WorldDrawContext,
        look: RenderPipelineRef,
        shape: &Made,
        wanted: &[Wanted],
    ) -> Option<u32> {
        if let Some(at) = self.at.get(&shape.id) {
            return Some(*at);
        }
        let count = shape.bits.words.len() as u32;
        let place = self.room.take(shape.id, count, WORDS).or_else(|| {
            // What this picture does not show makes room.
            let used = |id: u64| wanted.iter().any(|(_, shape, ..)| shape.id == id);
            let room = &mut self.room;
            self.at.retain(|id, _| {
                let used = used(*id);
                if !used {
                    room.free(*id);
                }
                used
            });
            room.take(shape.id, count, WORDS)
        });
        let Some(place) = place else {
            log::debug!("no room for a guide's shape");
            return None;
        };
        let bytes: Vec<u8> = shape
            .bits
            .words
            .iter()
            .flat_map(|w| w.to_ne_bytes())
            .collect();
        if let Err(error) = draw.write_pipeline_buffer(look, 1, place * 4, &bytes) {
            log::debug!("a guide's shape is not drawn: {error:?}");
            self.room.free(shape.id);
            return None;
        }
        self.at.insert(shape.id, place);
        Some(place)
    }
}

/// The creatures and the blocks drawn like them that a shape may lie before.
fn things(host: &dyn ClientHost, eye: [f64; 3], wanted: &[Wanted]) -> (Vec<Thing>, Vec<[i32; 3]>) {
    let Some(level) = host.client_session().client_level() else {
        return Default::default();
    };
    let around = |far: f64| (eye.map(|v| v - far), eye.map(|v| v + far));
    let (low, high) = around(AWAY[0]);
    let creatures = level.entities_in(host, low, high).unwrap_or_default();
    let creatures = creatures
        .into_iter()
        .filter_map(|one| one.bounding_box(host));
    let (low, high) = around(AWAY[1]);
    let whole = |v: [f64; 3]| v.map(|v| v.floor() as i32);
    let blocks = level.block_entities(host, whole(low), whole(high));
    let blocks = blocks.unwrap_or_default().into_iter();
    // A guide itself is a plain block.
    let blocks = blocks
        .filter(|block| block.id != "openblocks:guide")
        .map(|block| {
            [
                block.pos.map(f64::from),
                block.pos.map(|v| f64::from(v) + 1.0),
            ]
        });
    let shapes: Vec<Thing> = wanted
        .iter()
        .map(|(pos, shape, ..)| {
            let bits = &shape.bits;
            let low: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i] + bits.low[i]));
            [
                low,
                std::array::from_fn(|i| low[i] + f64::from(bits.size[i])),
            ]
        })
        .collect();
    let far = |thing: &Thing| -> f64 {
        let middle = |i: usize| (thing[0][i] + thing[1][i]) / 2.0 - eye[i];
        (0..3).map(|i| middle(i) * middle(i)).sum()
    };
    let mut found: Vec<Thing> = creatures
        .chain(blocks)
        .map(|[low, high]| [low.map(|v| v - PAST), high.map(|v| v + PAST)])
        .filter(|thing| shapes.iter().any(|shape| is_before(*shape, *thing, eye)))
        .collect();
    found.sort_by(|a, b| far(a).total_cmp(&far(b)));
    found.truncate(MOST_THINGS);
    // After the glass, nothing behind it can be drawn: a ray that meets some keeps the first
    // turn's picture, in which the glass is over the shape and a creature over the boxes before it.
    let end = |corner: &[f64; 3]| -> f64 {
        let square: f64 = (0..3).map(|i| (corner[i] - eye[i]).powi(2)).sum();
        square.sqrt() + 1.0
    };
    let end = shapes.iter().flatten().map(end).fold(0.0, f64::max);
    let end = end.min(AWAY[0]);
    let mut looked = HashSet::new();
    let mut blended = Vec::new();
    for at in found
        .iter()
        .flat_map(|thing| points(*thing))
        .flat_map(|to| on_the_way(eye, to, end))
    {
        if looked.insert(at)
            && level
                .block(host, at)
                .is_some_and(|block| is_blended(&block.id(host)))
        {
            if blended.len() == MOST_BLENDED {
                return Default::default();
            }
            blended.push(at);
        }
    }
    (found, blended)
}

/// Which pixels a slab is for, as the shader reads it.
#[derive(Clone, Copy)]
enum Pixels {
    All = 0,
    NoThing = 1,
    Things = 2,
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    match event.stage {
        RenderLevelStage::AfterOpaqueBlocks => first_turn(host, event),
        RenderLevelStage::AfterTranslucentBlocks => {
            let quads = std::mem::take(&mut lock(&SHAPES).later);
            if let Some(look) = lock(&LOOK).filter(|_| !quads.is_empty())
                && let Err(error) = event.draw.pipeline_quads(look, &quads)
            {
                log::debug!("the guides' shapes are not drawn: {error:?}");
            }
        }
        _ => {}
    }
}

fn first_turn(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let mut shapes = lock(&SHAPES);
    shapes.later.clear();
    shapes.pictures += 1;
    let pictures = shapes.pictures;
    if pictures.is_multiple_of(FORGOTTEN) {
        shapes.known.retain(|_, k| pictures - k.seen < FORGOTTEN);
    }
    let wanted = shapes.wanted();
    let Some(look) = lock(&LOOK).filter(|_| !wanted.is_empty()) else {
        return;
    };

    let camera = event.view.camera;
    let ticks = shapes.ticks;
    if shapes.things_of != Some(ticks) {
        shapes.things_of = Some(ticks);
        (shapes.things, shapes.blended) = things(host, camera, &wanted);
    }
    let count = shapes.things.len();
    let counts = count + shapes.blended.len() * 256;
    let vector = |[x, y, z]: [f64; 3], w: f32| [x as f32, y as f32, z as f32, w];
    let mut heads: Vec<[f32; 4]> = Vec::new();
    let (mut first_quads, mut later) = (Vec::new(), Vec::new());
    for (pos, shape, scale, colour) in &wanted {
        let Some(first) = shapes.hand_over(&mut *event.draw, look, shape, &wanted) else {
            continue;
        };
        let bits = &shape.bits;
        let corner: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i] + bits.low[i]));
        let eye: [f64; 3] = std::array::from_fn(|i| camera[i] - corner[i]);
        let part = |shift: u32| f64::from(colour >> shift & 0xFF) / 255.0;
        let mut add = |slab: Slab, pixels: Pixels, quads: &mut Vec<PipelineQuad>| {
            let number = heads.len() / VECTORS;
            if number == MOST_SLABS {
                return;
            }
            heads.extend([
                vector(eye.map(|v| -v), *scale),
                vector(slab.low, first as f32),
                vector(slab.high, (first + bits.bricks) as f32),
                vector(bits.size.map(f64::from), pixels as u8 as f32),
                vector([part(16), part(8), part(0)], counts as f32),
            ]);
            let uv = [[number as f32, 0.0]; 4];
            quads.extend(slab.quads(eye).into_iter().map(|corners| {
                let corners = corners.map(|at| std::array::from_fn(|i| at[i] + corner[i]));
                PipelineQuad::new(corners, uv, 0xFFFF_FFFF)
            }));
        };
        if count == 0 {
            add(whole(bits.size), Pixels::All, &mut first_quads);
            continue;
        }
        add(whole(bits.size), Pixels::NoThing, &mut first_quads);
        for slab in slabs(bits.size, eye) {
            add(slab, Pixels::Things, &mut later);
        }
    }
    let mut boxes: Vec<[f32; 4]> = shapes
        .things
        .iter()
        .flatten()
        .map(|at| vector(std::array::from_fn(|i| at[i] - camera[i]), 0.0))
        .collect();
    if !boxes.is_empty() {
        boxes.resize(MOST_THINGS * 2, [0.0; 4]);
        let low =
            |at: &[i32; 3]| vector(std::array::from_fn(|i| f64::from(at[i]) - camera[i]), 0.0);
        boxes.extend(shapes.blended.iter().map(low));
    }
    let bytes = |vectors: &[[f32; 4]]| -> Vec<u8> {
        let numbers = vectors.iter().flatten();
        numbers.flat_map(|v| v.to_ne_bytes()).collect()
    };
    let after = (MOST_SLABS * VECTORS * 16) as u32;
    let draw = &mut *event.draw;
    let done = draw
        .write_pipeline_buffer(look, 0, 0, &bytes(&heads))
        .and_then(|()| {
            if boxes.is_empty() {
                return Ok(());
            }
            draw.write_pipeline_buffer(look, 0, after, &bytes(&boxes))
        })
        .and_then(|()| draw.pipeline_quads(look, &first_quads));
    match done {
        Ok(()) => shapes.later = later,
        Err(error) => log::debug!("the guides' shapes are not drawn: {error:?}"),
    }
}
