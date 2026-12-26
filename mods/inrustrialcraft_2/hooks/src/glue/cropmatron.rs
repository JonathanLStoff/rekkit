//! The cropmatron (`TileEntityCropmatron`): EU in, a 9 x 3 x 9 box scanned one spot a tick for
//! crops, which it feeds with the fertilizer, hydrating cells and weed-ex in its slots.

use super::crops;
use super::furnaces::{consume_one, id_at};
use super::{eu, kit};
use ic2::crops::cropmatron::{Feed, MAX_ENERGY, MAX_INPUT, Matron};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};

const FERTILIZER: &str = "inrustrialcraft_2:fertilizer";
const HYDRATION: &str = "inrustrialcraft_2:hydration_cell";
const WEED_EX: &str = "inrustrialcraft_2:weed_ex";
/// The uses of a weed-ex can.
const WEED_EX_USES: u32 = 64;
const FERTILIZER_SLOT: usize = 0;
const CELL_SLOT: usize = 3;
const WEED_EX_SLOT: usize = 6;
/// The nine slots' positions in the screen (fertilizer, hydrating cells, weed-ex, each a column).
const PLACES: [[f32; 2]; 9] = [
    [62.0, 20.0],
    [62.0, 38.0],
    [62.0, 56.0],
    [98.0, 20.0],
    [98.0, 38.0],
    [98.0, 56.0],
    [134.0, 20.0],
    [134.0, 38.0],
    [134.0, 56.0],
];

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("crop_matron")
        .blocks(&["crop_matron"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, MatronBlock) {
        log::error!("inrustrialcraft_2:crop_matron: {error:?}");
    }
    eu::joins(r, &entity, eu::everywhere);
    kit::container(
        r,
        "crop_matron",
        PLACES.len(),
        [&[6, 7, 8], &[3, 4, 5], &[0, 1, 2]],
    );
}

/// Whether slot `slot` takes `id` from a player: fertilizer, hydrating cells, weed-ex.
pub fn takes(slot: usize, id: &str) -> bool {
    match slot {
        0..=2 => id == FERTILIZER,
        3..=5 => id == HYDRATION,
        _ => id == WEED_EX,
    }
}

/// One tick: energy in, one scan step, and the feed of the crop it finds.
fn tick_matron(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut matron = machine::load::<Matron>(&entity.nbt).unwrap_or_default();
    let mut buffer = eu::load(&entity.nbt);
    buffer.capacity = MAX_ENERGY;
    buffer.max_in = MAX_INPUT;
    buffer.over = 0;
    buffer.energy = buffer.energy.min(MAX_ENERGY);
    matron.energy = buffer.energy;
    if let Some((x, y, z)) = matron.advance() {
        let at = [pos[0] + x, pos[1] + y, pos[2] + z];
        if game.native_block(at) == crops::CROP {
            feed(game, entity, at, &mut matron);
        }
    }
    buffer.energy = matron.energy;
    machine::store(&mut entity.nbt, &matron);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = vec![buffer.energy];
}

/// The crop at `at`: fertilizer, hydration and weed-ex as the slots allow, and the items used up.
fn feed(game: &mut Game, entity: &mut Entity, at: [i32; 3], matron: &mut Matron) {
    let Some(mut plant) = crops::load(game, at) else {
        return;
    };
    let feed = Feed {
        fertilizer: id_at(game, entity, FERTILIZER_SLOT).as_deref() == Some(FERTILIZER),
        cell_water: match (id_at(game, entity, CELL_SLOT), &entity.items[CELL_SLOT]) {
            (Some(id), Some(cell)) if id == HYDRATION => crops::CELL_WATER - cell.damage() as i32,
            _ => 0,
        },
        weed_ex: id_at(game, entity, WEED_EX_SLOT).as_deref() == Some(WEED_EX),
    };
    let step = {
        let mut rng = |n: u32| kit::roll(game, n);
        matron.feed(&mut plant, feed, &mut rng)
    };
    if let (true, Some(slot)) = (step.fertilized, entity.items.get_mut(FERTILIZER_SLOT)) {
        consume_one(game, slot);
    }
    if let (true, Some(slot)) = (step.hydrated > 0, entity.items.get_mut(CELL_SLOT)) {
        wear(slot, step.hydrated as u32, crops::CELL_WATER as u32);
    }
    if let (true, Some(slot)) = (step.weed_ex, entity.items.get_mut(WEED_EX_SLOT)) {
        wear(slot, 1, WEED_EX_USES);
    }
    crops::store(game, at, &plant);
}

/// Uses up `uses` of the item in `slot`; it is gone after `most` of them.
fn wear(slot: &mut Option<ItemStack>, uses: u32, most: u32) {
    if let Some(item) = slot {
        item.set_damage(item.damage() + uses);
        if item.damage() >= most {
            *slot = None;
        }
    }
}

struct MatronBlock;

#[mod_api::horizon_part]
impl BlockPart for MatronBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for MatronBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick_matron);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(kit::screen(&PLACES))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let energy = event.data.first().copied().unwrap_or(0);
        let mut page = Page::new(
            event.draw,
            event.origin,
            "inrustrialcraft_2:gui/gui_cropmatron",
            kit::SIZE,
        );
        kit::bolt(&mut page, [24.0, 20.0], kit::scaled(energy, MAX_ENERGY, 14));
        page.text(&format!("{energy} EU"), [24.0, 38.0], LABEL);
        kit::labels(&mut page, "Crop-Matron");
    }
}
