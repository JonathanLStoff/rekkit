//! Draws the guides' shapes; `ox::guide::shape_draw` says how. A guide is looked at as its block
//! entity is submitted, and all of them are drawn together after the world's see-through blocks.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::guide::block_entity::{Guide, shows};
use ox::guide::block_model::Orientation;
use ox::guide::shape_draw::{Bits, Room, scales, slabs};

const PIPELINE: &str = "openblocks:guide";
const MARKER: &str = "openblocks:block/guide";
/// Vectors of a slab in the shader's first buffer.
const VECTORS: usize = 5;
const MOST_SLABS: usize = 1024;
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
            .reads_buffer("slabs", (MOST_SLABS * VECTORS * 16) as u32)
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

pub fn render_level_stage(event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let mut shapes = lock(&SHAPES);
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
    let mut heads: Vec<[f32; 4]> = Vec::new();
    let mut quads = Vec::new();
    for (pos, shape, scale, colour) in &wanted {
        let Some(first) = shapes.hand_over(&mut *event.draw, look, shape, &wanted) else {
            continue;
        };
        let bits = &shape.bits;
        let corner: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i] + bits.low[i]));
        let eye: [f64; 3] = std::array::from_fn(|i| camera[i] - corner[i]);
        let part = |shift: u32| f64::from(colour >> shift & 0xFF) / 255.0;
        let vector = |[x, y, z]: [f64; 3], w: f32| [x as f32, y as f32, z as f32, w];
        for slab in slabs(bits.size, eye) {
            let number = heads.len() / VECTORS;
            if number == MOST_SLABS {
                break;
            }
            heads.extend([
                vector(eye.map(|v| -v), *scale),
                vector(slab.low, first as f32),
                vector(slab.high, (first + bits.bricks) as f32),
                vector(bits.size.map(f64::from), 0.0),
                vector([part(16), part(8), part(0)], 0.0),
            ]);
            let uv = [[number as f32, 0.0]; 4];
            quads.extend(slab.quads(eye).into_iter().map(|corners| {
                let corners = corners.map(|at| std::array::from_fn(|i| at[i] + corner[i]));
                PipelineQuad::new(corners, uv, 0xFFFF_FFFF)
            }));
        }
    }
    let bytes: Vec<u8> = heads
        .iter()
        .flatten()
        .flat_map(|v| v.to_ne_bytes())
        .collect();
    let done = event
        .draw
        .write_pipeline_buffer(look, 0, 0, &bytes)
        .and_then(|()| event.draw.pipeline_quads(look, &quads));
    if let Err(error) = done {
        log::debug!("the guides' shapes are not drawn: {error:?}");
    }
}
