//! Draws tanks: the frame and the fluid of those in the world, and of those in a hand.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use mod_api::*;
use ox::xp::tank_fluid::FluidTank;
use ox::xp::tank_render::{fluid, frame, joins};
use ox::xp::xpjuice;
use rekkit_hooks::model_box::block_box;

use super::{tank, tank_item};

/// How far a tank is seen, in blocks: further than other block entities, for its frame is all
/// there is of an empty one.
pub const VIEW: f64 = 128.0;

const FRAME_SPRITE: &str = "openblocks:block/tank";
/// The frame is all of one colour, the first of its sprite.
const FRAME_PART: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const WHITE: u32 = 0xFF_FFFF;
const MODEL: &str = "openblocks:tank";
const FRAME_MODEL: &str = "openblocks:item/tank";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The tanks seen in one tick, so that none is read once by each of its neighbours in every frame.
#[derive(Default)]
struct Seen {
    level: Option<LevelRef>,
    tick: i64,
    tanks: HashMap<[i32; 3], Option<Arc<FluidTank>>>,
}

static SEEN: LazyLock<Mutex<Seen>> = LazyLock::new(Mutex::default);

fn seen(
    host: &dyn ClientHost,
    level: LevelRef,
    tick: i64,
    pos: [i32; 3],
) -> Option<Arc<FluidTank>> {
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if seen.tick != tick || seen.level != Some(level) {
        (seen.tick, seen.level) = (tick, Some(level));
        seen.tanks.clear();
    }
    let read = || {
        let block = level.block(host, pos)?;
        if block.id(host) != tank::TANK {
            return None;
        }
        let data = host.block_entity(level, pos)?.data(host)?;
        Some(Arc::new(tank::read(&data)))
    };
    seen.tanks.entry(pos).or_insert_with(read).clone()
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let draw = &mut *event.draw;
    let pos = event.pos;
    let tick = draw.game_time();
    let around = |to: [i32; 3]| {
        let place = std::array::from_fn(|i| pos[i] + to[i]);
        seen(host, level, tick, place)
    };
    let own = tank::read(&event.entity.nbt);
    // Neither is shaded by the side it is on.
    draw.set_shade(false);
    for [low, high] in frame(|to| around(to).is_some_and(|other| joins(&own, &other))) {
        for (corners, _) in block_box(low, high) {
            draw.quad(FRAME_SPRITE, corners, FRAME_PART, WHITE);
        }
    }
    let Some(look) = look(host, &own) else {
        return;
    };
    let sprite = look.sprite;
    let time = tick as f64 + f64::from(draw.partial());
    for (corners, part) in fluid(&own, pos, around, time) {
        let part = part.map(|edge| edge * 16.0);
        draw.quad(&sprite, corners, part, look.tint & WHITE);
    }
}

fn look(host: &dyn ClientHost, held: &FluidTank) -> Option<FluidLook> {
    let key = host.fluid_key(held.fluid_id()?)?;
    host.fluid_look(&FluidStack::new(key, held.amount_mb()))
}

pub fn register_special_model_renderer(event: &mut RegisterSpecialModelRendererEvent<'_>) {
    event.renderers.register(MODEL.to_owned(), Arc::new(InHand));
}

/// A tank item: the frame, and its fluid as a block as high as there is of it.
struct InHand;

impl SpecialModelRenderer for InHand {
    fn extract(
        &self,
        host: &dyn ClientHost,
        stack: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        let mut parts = vec![SpecialModelPart::new(FRAME_MODEL)];
        let held = tank_item::contents(stack);
        let Some(look) = look(host, &held) else {
            return Ok(parts);
        };
        let height = held.amount_mb() as f32 / held.capacity_mb.max(1) as f32;
        #[rustfmt::skip]
        let squeezed = [
            1.0, 0.0, 0.0, 0.0,
            0.0, height, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
        ];
        // A part is a model with a sprite of its own: other fluids have their colour only.
        let model = match held.fluid_id() {
            Some(xpjuice::ID) => "openblocks:item/tank_xpjuice",
            Some("minecraft:water") => "openblocks:item/tank_water",
            Some("minecraft:lava") => "openblocks:item/tank_lava",
            _ => "openblocks:item/tank_other",
        };
        parts.push(
            SpecialModelPart::new(model)
                .with_transform(squeezed)
                .with_tints(vec![0xFF00_0000 | look.tint]),
        );
        Ok(parts)
    }
}
