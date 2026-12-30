//! Draws the pumping bellows, the hungry chest with its lid, and the wand on an arcane worktable. How they look at
//! a moment is in `tc::render::devices`.
//!
//! The bellows and the chest are drawn whole: their still block models are for the items and the particles.

use super::bellows::PUMPS;
use super::hungry_chest::LIDS;
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};
use tc::arcane_worktable::WAND;
use tc::bellows::Facing;
use tc::items::wand_vis::CastingWand;
use tc::render::devices::{
    BAG, BELLOWS_SHEET, CHEST_BASE, CHEST_SHEET, Cuboid, HIGH_PLANK, KNOB, LID, LOW_PLANK,
    MIDDLE_PLANK, NOZZLE, WAND_AT, WAND_SCALE, bag_scale, bellows_turn, chest_turn, lid_turn,
    plank_shift, wand_code, wand_place,
};
use tc::{arcane_worktable, bellows, hungry_chest};

const BELLOWS: &str = "thaumrust_3:block/bellows";
const CHEST: &str = "thaumrust_3:block/chesthungry";
const WHITE: u32 = 0xFF_FFFF;

/// The wand on a table, as the clients get it.
const SHOWN_WAND: &str = "shown_wand";

/// The items of [`CastingWand::ALL`].
static WANDS: OnceLock<[ItemKey; 3]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(bellows::BLOCK);
    r.block_entity_part_on_block(block, BellowsLook);
    let block = r.block_key(hungry_chest::BLOCK);
    r.block_entity_part_on_block(block, ChestLook);

    // The same keys each time.
    let _ = WANDS.set(CastingWand::ALL.map(|wand| r.item_key(wand.id())));
    // By its type: what the clients are told is not asked by block.
    let table = r.block_entity_type_key(arcane_worktable::BLOCK);
    if let Err(error) = r.block_entity_part(&table, TableLook) {
        log::error!("no wand is drawn on arcane worktables: {error:?}");
    }
}

pub fn model(sheet: [u32; 2], parts: &[(&str, Cuboid)]) -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for (name, part) in parts {
        let [u, v] = part.sheet;
        let cube = CubeListBuilder::create().tex_offs(u, v);
        let cube = cube.add_box(part.origin, part.size);
        let [x, y, z] = part.pivot;
        mesh.add_or_replace_child(root, name, cube, PartPose::offset(x, y, z));
    }
    LayerDefinition::create(mesh, sheet[0], sheet[1]).bake_root()
}

fn facing(host: &dyn ClientHost, state: BlockState) -> Option<Facing> {
    let state = host.block_state_string(state)?;
    let (_, value) = state.split_once("facing=")?;
    Facing::from_name(value.split([',', ']']).next()?)
}

// The bellows.

struct BellowsModel {
    still: ModelPart,
    low: ModelPart,
    high: ModelPart,
    bag: ModelPart,
}

static BELLOWS_MODEL: LazyLock<BellowsModel> = LazyLock::new(|| {
    let one = |part| model(BELLOWS_SHEET, &[("part", part)]);
    BellowsModel {
        still: model(
            BELLOWS_SHEET,
            &[("middle", MIDDLE_PLANK), ("nozzle", NOZZLE)],
        ),
        low: one(LOW_PLANK),
        high: one(HIGH_PLANK),
        bag: one(BAG),
    }
});

struct BellowsLook;

#[mod_api::horizon_part]
impl BlockPart for BellowsLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for BellowsLook {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let inflation = PUMPS.inflation(&event.pos);
        let turn = facing(host, event.state).map_or(0.0, bellows_turn);
        let shift = plank_shift(inflation);
        let parts = &*BELLOWS_MODEL;
        let draw = &mut *event.draw;

        draw.translate([0.5, 0.0, 0.5]);
        draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
        draw.model_part(&parts.still, BELLOWS, WHITE);
        for (plank, up) in [(&parts.low, shift), (&parts.high, -shift)] {
            draw.push();
            draw.translate([0.0, up, 0.0]);
            draw.model_part(plank, BELLOWS, WHITE);
            draw.pop();
        }
        draw.push();
        draw.translate([0.0, 0.5, 0.0]);
        draw.scale(bag_scale(inflation));
        draw.model_part(&parts.bag, BELLOWS, WHITE);
        draw.pop();
    }
}

// The bellows as an item: the bag pumps with the age of the player who looks at it.

/// The type of its special item model, and the models it is drawn from: the block model's parts with the bag full,
/// the low one of the two moving planks for both.
const ITEM_LOOK: &str = "thaumrust_3:arcane_bellows";
const ITEM_STILL: &str = "thaumrust_3:item/arcane_bellows_still";
const ITEM_PLANK: &str = "thaumrust_3:item/arcane_bellows_plank";
const ITEM_BAG: &str = "thaumrust_3:item/arcane_bellows_bag";

pub fn special_models(event: &mut RegisterSpecialModelRendererEvent<'_>) {
    let each_frame = SpecialModelContext::FRAME;
    let look = Arc::new(BellowsItem);
    event
        .renderers
        .register_with_context(ITEM_LOOK.into(), each_frame, look);
}

struct BellowsItem;

impl SpecialModelRenderer for BellowsItem {
    fn extract(
        &self,
        host: &dyn ClientHost,
        _: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        let player = host.local_player();
        let age = player.and_then(|player| player.entity().tick_count(host));
        Ok(item_parts(item_inflation(age.unwrap_or(0))))
    }
}

/// `TileBellowsRenderer:25-28`.
fn item_inflation(ticks: i32) -> f32 {
    (ticks as f32 / 8.0).sin() * 0.3 + 0.7
}

fn item_parts(inflation: f32) -> Vec<SpecialModelPart> {
    let shift = plank_shift(inflation);
    let high = (HIGH_PLANK.pivot[1] - LOW_PLANK.pivot[1]) / 16.0;
    // About the middle of the block, against the full bag of the model.
    let tall = bag_scale(inflation)[1] / bag_scale(1.0)[1];
    let mut bag = SpecialModelPart::IDENTITY;
    bag[5] = tall;
    bag[7] = 0.5 * (1.0 - tall);
    vec![
        SpecialModelPart::new(ITEM_STILL),
        SpecialModelPart::new(ITEM_PLANK).translated([0.0, shift, 0.0]),
        SpecialModelPart::new(ITEM_PLANK).translated([0.0, high - shift, 0.0]),
        SpecialModelPart::new(ITEM_BAG).with_transform(bag),
    ]
}

// The chest.

static CHEST_MODEL: LazyLock<ModelPart> = LazyLock::new(|| {
    model(
        CHEST_SHEET,
        &[("base", CHEST_BASE), ("lid", LID), ("knob", KNOB)],
    )
});

struct ChestLook;

#[mod_api::horizon_part]
impl BlockPart for ChestLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChestLook {
    /// An open lid stays within the margin the engine has around a block.
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let draw = &mut *event.draw;
        let open = lid_turn(LIDS.openness(&event.pos, draw.partial()));
        let mut chest = CHEST_MODEL.clone();
        for name in ["lid", "knob"] {
            if let Some(part) = chest.get_child_mut(name) {
                part.x_rot = open;
            }
        }
        draw.translate([0.0, 1.0, 1.0]);
        draw.scale([1.0, -1.0, -1.0]);
        let turn = chest_turn(facing(host, event.state));
        draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5; 3]);
        draw.model_part(&chest, CHEST, WHITE);
    }
}

// The wand on the worktable.

/// The wands the clients were last told of, by table; one without a wand is not in it.
static TOLD: Mutex<Vec<(LevelRef, [i32; 3], i8)>> = Mutex::new(Vec::new());

/// Notes what lies on the table at `pos`; true when that is new.
fn note<L: PartialEq>(
    told: &mut Vec<(L, [i32; 3], i8)>,
    level: L,
    pos: [i32; 3],
    code: i8,
) -> bool {
    let kept = told.iter().position(|(l, p, _)| *l == level && *p == pos);
    let before = kept.map_or(0, |i| told.swap_remove(i).2);
    if code != 0 {
        told.push((level, pos, code));
    }
    before != code
}

fn code(items: &[Option<ItemStack>]) -> i8 {
    let wand = items.get(WAND).and_then(Option::as_ref);
    let place = wand.zip(WANDS.get()).and_then(|(stack, wands)| {
        let item = stack.item();
        wands.iter().position(|wand| *wand == item)
    });
    wand_code(place.map(|place| CastingWand::ALL[place]))
}

struct TableLook;

#[mod_api::horizon_part]
impl BlockPart for TableLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for TableLook {
    /// A wand put in or taken by hand changes nothing the worktable's own tick would send.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let code = code(&event.entity.items);
        let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
        let new = note(&mut told, game.level, event.pos, code);
        drop(told);
        if new {
            game.sync(event.pos);
        }
    }

    /// Also without a wand: a client keeps what it is not told anew.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        sent.insert(SHOWN_WAND.into(), Tag::Byte(code(&event.entity.items)));
        Some(sent)
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::Byte(code)) = event.entity.nbt.get(&SHOWN_WAND.into()) else {
            return;
        };
        let wand = wand_place(*code).zip(WANDS.get());
        let Some(stack) = wand.and_then(|(place, wands)| ItemStack::new(wands[place], 1)) else {
            return;
        };
        let draw = &mut *event.draw;
        draw.translate(WAND_AT);
        // Laid on its back, then its top to the south.
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
        draw.scale(WAND_SCALE);
        draw.item(&stack, ItemDisplayContext::None, None, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clients_are_told_once_of_each_change_on_a_table() {
        let mut told = Vec::new();
        let (a, b) = ([1, 60, 2], [1, 61, 2]);
        assert!(!note(&mut told, 'x', a, 0), "an empty table is nothing new");
        assert!(note(&mut told, 'x', a, 2));
        assert!(!note(&mut told, 'x', a, 2));
        assert!(note(&mut told, 'x', b, 2), "another table");
        assert!(note(&mut told, 'y', a, 2), "another dimension");
        assert!(note(&mut told, 'x', a, 3), "another wand");
        assert!(note(&mut told, 'x', a, 0));
        assert_eq!(told.len(), 2, "a table without a wand is forgotten");
    }

    #[test]
    fn the_item_pumps_between_two_fifths_and_full() {
        assert!((item_inflation(0) - 0.7).abs() < 1e-6);
        let all: Vec<f32> = (0..200).map(item_inflation).collect();
        let low = all.iter().copied().fold(f32::MAX, f32::min);
        let high = all.iter().copied().fold(f32::MIN, f32::max);
        assert!((low - 0.4).abs() < 0.01 && (high - 1.0).abs() < 0.01);
    }

    #[test]
    fn the_items_planks_and_bag_close_about_the_middle() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let full = item_parts(1.0);
        assert!(near(full[1].transform[7], 0.0) && near(full[2].transform[7], 0.875));
        assert!(near(full[3].transform[5], 1.0) && near(full[3].transform[7], 0.0));
        for inflation in [0.4, 0.7] {
            let parts = item_parts(inflation);
            let [low, high] = [1, 2].map(|part: usize| parts[part].transform[7]);
            assert!(low > 0.0 && near(low + high, 0.875), "{inflation}");
            let bag = parts[3].transform;
            assert!(bag[5] < 1.0 && near(bag[5] * 0.5 + bag[7], 0.5));
        }
    }

    #[test]
    fn the_models_have_all_their_parts() {
        let mut chest = CHEST_MODEL.clone();
        for name in ["base", "lid", "knob"] {
            assert!(chest.get_child_mut(name).is_some(), "{name}");
        }
        let mut still = BELLOWS_MODEL.still.clone();
        for name in ["middle", "nozzle"] {
            assert!(still.get_child_mut(name).is_some(), "{name}");
        }
    }
}
