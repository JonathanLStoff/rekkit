//! The crop block (`TileEntityCrop`): a block entity that holds its `Plant`, ticks it, takes the
//! player's seeds, fertilizer, weed-ex and crop sticks, and gives back the harvest.

use super::kit;
use ic2::crops::cards;
use ic2::crops::plant::{Around, Cell, Click, Entity as Who, Plant, Spread};
use ic2::crops::seeds::{self, Seed};
use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

pub(super) const CROP: &str = "inrustrialcraft_2:crop";
const FERTILIZER: &str = "inrustrialcraft_2:fertilizer";
const WEED_EX: &str = "inrustrialcraft_2:weed_ex";
const WATER_CELL: &str = "inrustrialcraft_2:water_cell";
const HYDRATION: &str = "inrustrialcraft_2:hydration_cell";
/// The uses of a hydrating cell, each one unit of water.
pub(super) const CELL_WATER: i32 = 10_000;
const AIR: &str = "minecraft:air";
const SPRITE: &str = "sprite";
const EMPTY: &str = "empty";
const DOUBLED: &str = "doubled";
const LIT: &str = "lit";
/// The block offsets of the four neighbours, in `plant::WEST, EAST, NORTH, SOUTH` order.
const SIDES: [[i32; 3]; 4] = [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("crop").blocks(&["crop"]).build();
    if let Err(error) = r.block_entity_part(&entity, CropBlock) {
        log::error!("inrustrialcraft_2:crop: {error:?}");
    }
    let bag = r.item_key(seeds::SEED_ITEM);
    r.item_part(bag, SeedBag);
}

/// Who ran into a crop since its last tick: entity id, and whether it is a player.
static TOUCHED: Mutex<BTreeMap<[i32; 3], (i32, bool)>> = Mutex::new(BTreeMap::new());

/// The `sprite` state of a crop: its texture number; sticks alone are `empty` or `doubled`.
fn sprite(plant: &Plant) -> String {
    match plant.card() {
        Some(card) => format!("crop_{:03}", card.sprite_index(plant.size)),
        None if plant.upgraded => DOUBLED.to_string(),
        None => EMPTY.to_string(),
    }
}

fn offset(pos: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [pos[0] + by[0], pos[1] + by[1], pos[2] + by[2]]
}

/// The crop saved at `pos`; None when there is no crop block entity there.
pub(super) fn load(game: &mut Game, pos: [i32; 3]) -> Option<Plant> {
    game.native_with_mod_block_entity(pos, |entity| {
        machine::load::<Plant>(&entity.nbt).unwrap_or_default()
    })
}

pub(super) fn store(game: &mut Game, pos: [i32; 3], plant: &Plant) {
    game.native_with_mod_block_entity(pos, |entity| machine::store(&mut entity.nbt, plant));
    show(game, pos, plant);
}

/// What the crop at `pos` reads around it (`TileEntityCrop.updateState` and its neighbours).
fn around(game: &mut Game, pos: [i32; 3]) -> Around {
    let (block, sky) = game.native_light(pos);
    let dirt_below = (2..=4)
        .take_while(|&depth| {
            let name = game.native_block([pos[0], pos[1] - depth, pos[2]]);
            name == cards::DIRT || name == cards::GRASS
        })
        .count() as i32;
    let cells = std::array::from_fn(|side| {
        let at = offset(pos, SIDES[side]);
        match game.native_block(at).as_str() {
            CROP => Cell::Crop(load(game, at).unwrap_or_default()),
            AIR => Cell::Air {
                ground: game.native_block(offset(at, [0, -1, 0])),
            },
            _ => Cell::Other,
        }
    });
    Around {
        light: i32::from(block.max(sky)),
        block_below: game.native_block(offset(pos, [0, -1, 0])),
        dirt_below,
        y: pos[1],
        sky_above: game.level.can_see_sky(&*game.host, pos).unwrap_or(false),
        cells,
        ..Around::default()
    }
}

/// `TileEntityCrop#g`: one tick of the plant, and what it spreads to its neighbours.
fn tick_crop(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    if game.native_block(offset(pos, [0, -1, 0])) != cards::FARMLAND {
        for item in crumble(game, &mut machine::load(&entity.nbt).unwrap_or_default()) {
            drop_stack(game, pos, &item);
        }
        game.pop_resource(pos, kit::made(CROP, 1));
        game.set_block(pos, AIR);
        return;
    }
    let mut plant = machine::load::<Plant>(&entity.nbt).unwrap_or_default();
    let touched = TOUCHED.lock().ok().and_then(|mut all| all.remove(&pos));
    if let Some((entity, is_player)) = touched {
        touch(game, pos, &mut plant, entity, is_player);
    }
    let env = if plant.is_due() {
        around(game, pos)
    } else {
        Around::default()
    };
    let spread = {
        let mut rng = |n: u32| kit::roll(game, n);
        plant.tick(&env, &mut rng)
    };
    if let Some(spread) = spread {
        spread_to(game, pos, spread);
    }
    machine::store(&mut entity.nbt, &plant);
    show(game, pos, &plant);
}

/// The look of the crop at `pos`; a block that already looks so is left alone.
fn show(game: &mut Game, pos: [i32; 3], plant: &Plant) {
    let lit = (plant.emitted_light() > 0).to_string();
    for (key, value) in [(SPRITE, sprite(plant)), (LIT, lit)] {
        if game.native_block_property(pos, key).as_ref() != Some(&value) {
            game.native_set_block_property(pos, key, &value);
        }
    }
}

/// `onEntityCollision`: a Venomilia's sting, and trampling, which leaves dirt.
fn touch(game: &mut Game, pos: [i32; 3], plant: &mut Plant, entity: i32, is_player: bool) {
    let living = u32::try_from(entity)
        .ok()
        .and_then(|id| game.host.entity(id))
        .and_then(|entity| game.host.living(entity));
    let sneaking = living
        .and_then(|living| living.entity().is_shift_key_down(&*game.host))
        .unwrap_or(false);
    let who = match (living, is_player) {
        (None, _) => Who::Other,
        (Some(_), true) => Who::Player { sneaking },
        (Some(_), false) => Who::Mob,
    };
    let contact = {
        let mut rng = |n: u32| kit::roll(game, n);
        plant.collide(who, &mut rng)
    };
    if let Some(living) = living {
        poison(game, living, contact.poison);
    }
    if contact.trampled {
        game.set_block(offset(pos, [0, -1, 0]), cards::DIRT);
    }
}

fn poison(game: &mut Game, living: LivingRef, ticks: Option<i32>) {
    if let (Some(ticks), Some(effect)) = (ticks, game.host.effect_key("minecraft:poison")) {
        let effect = ActiveEffect::new(effect, ticks, 0, false, true, true);
        living.add_effect(game.host, &effect);
    }
}

/// What a crop leaves when its block goes: the harvest and seeds, and the second stick. The first
/// is the block's own drop.
fn crumble(game: &mut Game, plant: &mut Plant) -> Vec<seeds::Stack> {
    let mut items = {
        let mut rng = |n: u32| kit::roll(game, n);
        plant.pick(false, &mut rng)
    };
    if plant.upgraded {
        items.push(seeds::Stack::plain(CROP, 1));
    }
    items
}

fn spread_to(game: &mut Game, pos: [i32; 3], spread: Spread) {
    match spread {
        Spread::Crop { side, plant } => store(game, offset(pos, SIDES[side]), &plant),
        Spread::Ground { side } => {
            let at = offset(pos, SIDES[side]);
            game.set_block(offset(at, [0, -1, 0]), cards::GRASS);
            game.set_block(at, "minecraft:short_grass");
        }
    }
}

/// The seed a crop seed stack carries (its custom data).
pub fn seed_of(held: &ItemStack) -> Option<Seed> {
    let data = bridge::custom_data(held);
    let number = |key: &str| data.get(key)?.parse::<i32>().ok();
    Some(Seed {
        card: data.get("id")?.clone(),
        growth: number("growth")?,
        gain: number("gain")?,
        resistance: number("resistance")?,
        scan: number("scan")?,
    })
}

pub fn set_seed(item: &mut ItemStack, seed: &Seed) {
    let data = HashMap::from([
        ("id".to_string(), seed.card.clone()),
        ("growth".to_string(), seed.growth.to_string()),
        ("gain".to_string(), seed.gain.to_string()),
        ("resistance".to_string(), seed.resistance.to_string()),
        ("scan".to_string(), seed.scan.to_string()),
    ]);
    bridge::set_custom_data(item, &data, None);
}

/// `rightclick` with something in hand; None when it is nothing for a crop, which is then harvested.
fn use_item(game: &mut Game, pos: [i32; 3], held: &ItemStack, id: &str) -> Option<bool> {
    let mut plant = load(game, pos)?;
    let bare = plant.card.is_none();
    let env = around(game, pos);
    let mut done = true;
    if bare && id == CROP && !plant.upgraded {
        plant.upgraded = true;
        game.consume_held();
    } else if let (true, Some(base)) = (bare, seeds::base_seed(id)) {
        let size = u32::try_from(base.stack_size).unwrap_or(1);
        done = held.count() >= size && plant.plant_base(base, &env);
        if done {
            for _ in 0..size {
                game.consume_held();
            }
        }
    } else if let (true, seeds::SEED_ITEM, Some(seed)) = (bare, id, seed_of(held)) {
        done = plant.plant(&seed, 1, &env);
        if done {
            game.consume_held();
        }
    } else if id == "minecraft:water_bucket" || id == WATER_CELL {
        done = plant.water < 10;
        plant.water = plant.water.max(10);
    } else if id == "minecraft:wheat_seeds" {
        done = plant.nutrients <= 50;
        if done {
            plant.nutrients += 25;
            game.consume_held();
        }
    } else if id == "minecraft:bone_meal" || id == FERTILIZER {
        done = plant.apply_fertilizer(true);
        if done {
            game.consume_held();
        }
    } else if id == HYDRATION {
        let left = CELL_WATER - held.damage() as i32;
        let taken = plant.apply_hydration(true, left);
        done = taken > 0;
        if done {
            game.damage_held(taken);
        }
    } else if id == WEED_EX {
        let used = {
            let mut rng = |n: u32| kit::roll(game, n);
            plant.apply_weed_ex(true, &mut rng)
        };
        if !used {
            return None;
        }
        game.damage_held(1);
    } else {
        return None;
    }
    if done {
        store(game, pos, &plant);
    }
    Some(done)
}

/// `Hooks::left_click_block`: takes the doubled stick back, or picks the crop.
pub fn left_click(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player.uuid(), None);
    if game.native_block(pos) == CROP {
        click(&mut game, pos, |plant, who, rng| plant.left_click(who, rng));
    }
}

/// Puts a harvested stack on the ground, with its seed data when it is a crop seed.
fn drop_stack(game: &mut Game, pos: [i32; 3], stack: &seeds::Stack) {
    let Ok(count) = u32::try_from(stack.count) else {
        return;
    };
    let Some(mut item) = game.engine(&kit::made(&stack.item, count)) else {
        return;
    };
    if let Some(seed) = &stack.seed {
        set_seed(&mut item, seed);
    }
    let dropped = game.stack(&item);
    game.pop_resource(pos, dropped);
}

/// A click on the plant itself, with what it drops and its sting.
fn click(
    game: &mut Game,
    pos: [i32; 3],
    act: impl FnOnce(&mut Plant, Who, &mut dyn FnMut(u32) -> u32) -> Click,
) {
    let Some(mut plant) = load(game, pos) else {
        return;
    };
    let before = plant.clone();
    let sneaking = game.is_sneaking();
    let click = {
        let mut rng = |n: u32| kit::roll(game, n);
        act(&mut plant, Who::Player { sneaking }, &mut rng)
    };
    for stack in &click.items {
        drop_stack(game, pos, stack);
    }
    if let Some(living) = kit::player(game) {
        poison(game, living, click.poison);
    }
    if plant != before {
        store(game, pos, &plant);
    }
}

/// The seed bag's tooltip: its stats from scan 4 (`ItemCropSeed`).
struct SeedBag;

#[mod_api::horizon_part]
impl ItemPart for SeedBag {
    /// `ItemCropSeed.d`: a scanned bag is named after its crop ("<name> Seeds"); others keep the default.
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let Some(seed) = seed_of(event.stack) else {
            return;
        };
        let key = seeds::name_key(Some(&seed));
        if key == "item.cropSeedUn" || key == "item.cropSeedInvalid" {
            return;
        }
        if let Some(card) = cards::card(&seed.card) {
            *event.name = Some(Text::literal(format!("{} Seeds", card.title)));
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(seed) = seed_of(event.stack) {
            for line in seeds::tooltip(&seed) {
                event.lines.push((Text::literal(line), 0xAA_AAAA));
            }
        }
    }
}

struct CropBlock;

#[mod_api::horizon_part]
impl BlockPart for CropBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        let done = use_item(&mut game, event.click.pos, held, &id)?;
        done.then_some(InteractionResult::Success)
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        let below = level.block_state([x, y - 1, z])?;
        let states = level.block_states();
        let name = BlockMetadata::name(&states, below.block()).ok()?;
        Some(name == cards::FARMLAND)
    }

    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let BlockPos { x, y, z } = event.pos;
        if let (false, Ok(mut touched)) = (level.is_client_side(), TOUCHED.lock()) {
            touched.insert([x, y, z], (event.entity, event.kind == "minecraft:player"));
        }
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?;
        let pos = event.pos;
        let mut plant = load(&mut game, pos)?;
        for stack in &crumble(&mut game, &mut plant) {
            drop_stack(&mut game, pos, stack);
        }
        None
    }

    /// Ripe redwheat (`emitRedstone`).
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, LIT) == Some("true") {
            event.signal = 15;
        }
    }

    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        let state = host.block_state_string(event.state)?;
        state.contains("lit=true").then_some(7)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        click(&mut game, event.click.pos, |plant, who, rng| {
            plant.right_click(who, rng)
        });
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CropBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick_crop);
    }
}
