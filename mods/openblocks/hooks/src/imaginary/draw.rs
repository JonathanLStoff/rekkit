//! What a player sees of imaginary blocks (`TileEntityImaginaryRenderer`): their quads, which come and
//! go slowly.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use mod_api::*;
use ox::base::config::settings;
use ox::imaginary::block_entity::Shape;
use ox::imaginary::fade::{argb, step};
use ox::imaginary::rule::sense;

use super::block_entity::drawing;
use super::glasses;

const MODELS: [&str; 6] = [
    "openblocks:block/imaginary/pencil_block",
    "openblocks:block/imaginary/pencil_panel",
    "openblocks:block/imaginary/pencil_half",
    "openblocks:block/imaginary/crayon_block",
    "openblocks:block/imaginary/crayon_panel",
    "openblocks:block/imaginary/crayon_half",
];
/// The longest step in seconds: a block nobody looked at goes on from where it was.
const LONGEST: f32 = 0.1;
/// More than are ever in view. The rest is of blocks long gone.
const MOST: usize = 8192;

static READY: Mutex<[Option<ModelRef>; 6]> = Mutex::new([None; 6]);
/// How much of each block shows, and since when.
type Shown = HashMap<[i32; 3], (f32, Instant)>;

static SHOWN: LazyLock<Mutex<Shown>> = LazyLock::new(Mutex::default);

fn shown() -> MutexGuard<'static, Shown> {
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn standalone_models(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend(MODELS.map(String::from));
}

pub fn resources_loaded(host: &dyn ClientHost) {
    let found = MODELS.map(|name| {
        let id = Identifier::parse(name).ok()?;
        match host.render_assets().model(&id) {
            Ok(model) => Some(model),
            Err(error) => {
                log::error!("{name} is not drawn: {error:?}");
                None
            }
        }
    });
    *READY.lock().unwrap_or_else(PoisonError::into_inner) = found;
}

/// A new block starts unseen.
pub fn appeared(pos: [i32; 3]) {
    shown().remove(&pos);
}

pub fn left_the_world() {
    shown().clear();
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let block = drawing(&event.entity.nbt);
    let visible = sense(Some(glasses::own(host)), block).visible;
    let part = {
        let mut shown = shown();
        if shown.len() > MOST {
            shown.clear();
        }
        let now = Instant::now();
        let (part, last) = shown.entry(event.pos).or_insert((0.0, now));
        let seconds = (now - *last).as_secs_f32().min(LONGEST);
        *part = step(*part, visible, seconds, settings().imaginary.fading_speed);
        *last = now;
        *part
    };
    let colour = argb(block.colour, part);
    if colour >> 24 == 0 {
        return;
    }
    let state = host.block_state_string(event.state).unwrap_or_default();
    let property = |key: &str| {
        let (_, rest) = state.split_once(key)?;
        rest.split([',', ']']).next()
    };
    let shape = Shape::of(property("shape=").unwrap_or_default());
    let kind = match shape {
        Shape::Block => 0,
        Shape::Panel | Shape::HalfPanel => 1,
        Shape::Stairs => 2,
    };
    let kind = if block.colour.is_some() {
        kind + 3
    } else {
        kind
    };
    let Some(model) = READY.lock().unwrap_or_else(PoisonError::into_inner)[kind] else {
        return;
    };
    let mut options = TerrainModelOptions::default();
    options.shade = TerrainShade::Off;
    let draw = &mut *event.draw;
    draw.push();
    match shape {
        Shape::Block => {}
        Shape::Panel => draw.translate([0.0, 1.0, 0.0]),
        Shape::HalfPanel => draw.translate([0.0, 0.5, 0.0]),
        Shape::Stairs => {
            let turn = match property("facing=").unwrap_or_default() {
                "east" => -90.0,
                "south" => 180.0,
                "west" => 90.0,
                _ => 0.0,
            };
            draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5, 0.0, 0.5]);
            draw.translate([0.0, 0.5, 0.0]);
            let _ = draw.terrain_model_colored(model, options, colour);
            draw.translate([0.0, 0.5, -0.5]);
        }
    }
    let _ = draw.terrain_model_colored(model, options, colour);
    draw.pop();
}
