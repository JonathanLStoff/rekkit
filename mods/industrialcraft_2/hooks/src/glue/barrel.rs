//! The booze barrel (`BlockBarrel`, `TileEntityBarrel`): it takes water, wheat, hops and sugar cane,
//! ages them, gives a mug of booze at its treetap, and drops its booze when it is broken. The booze
//! and the empty mug are items of their own; what a barrel holds is the item's value.

use super::{consumables, kit};
use ic2::barrel::{self, Barrel, Offer, Potion, Step};
use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::collections::HashMap;

pub const BARREL: &str = "industrialcraft_2:barrel";
const BOOZE: &str = "industrialcraft_2:booze_mug";
const MUG: &str = "industrialcraft_2:stone_mug";
const SCAFFOLD: &str = "industrialcraft_2:scaffold";
const TREETAP: &str = "industrialcraft_2:treetap";
const WATER_CELL: &str = "industrialcraft_2:water_cell";
const HOPS: &str = "industrialcraft_2:hops";
const BUCKET: &str = "minecraft:bucket";
const WATER_BUCKET: &str = "minecraft:water_bucket";
const WHEAT: &str = "minecraft:wheat";
const SUGAR: &str = "minecraft:sugar_cane";
const VALUE: &str = "value";

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("barrel").blocks(&["barrel"]).build();
    if let Err(error) = r.block_entity_part(&entity, BarrelBlock) {
        log::error!("{BARREL}: {error:?}");
    }
    let block = r.block_key(BARREL);
    r.block_part(block, BarrelBlock);
    let barrel = r.item_key(BARREL);
    r.item_part(barrel, BarrelItem);
    let booze = r.item_key(BOOZE);
    r.item_part(booze, Booze);
    let mug = r.item_key(MUG);
    r.item_part(mug, Mug);
}

/// What a barrel holds, as the item's value (`calculateMetaValue`), and back again.
pub fn value_of(item: &ItemStack) -> i32 {
    bridge::custom_data(item)
        .get(VALUE)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

fn with_value(item: &mut ItemStack, value: i32) {
    let entry = HashMap::from([(VALUE.to_string(), value.to_string())]);
    bridge::set_custom_data(item, &entry, None);
}

/// A stack of `id` carrying `value`.
fn valued(game: &Game, id: &str, value: i32) -> Option<ItemStack> {
    let mut item = game.engine(&kit::made(id, 1))?;
    with_value(&mut item, value);
    Some(item)
}

/// The barrel at `pos`; None when there is no barrel block entity there.
fn load(game: &mut Game, pos: [i32; 3]) -> Option<Barrel> {
    game.native_with_mod_block_entity(pos, |entity| {
        machine::load::<Barrel>(&entity.nbt).unwrap_or_default()
    })
}

fn store(game: &mut Game, pos: [i32; 3], barrel: &Barrel) {
    game.native_with_mod_block_entity(pos, |entity| machine::store(&mut entity.nbt, barrel));
    let tapped = match barrel.treetap {
        2 => "north",
        3 => "south",
        4 => "west",
        5 => "east",
        _ => "none",
    };
    if game.native_block_property(pos, "tapped").as_deref() != Some(tapped) {
        game.native_set_block_property(pos, "tapped", tapped);
    }
}

/// `TileEntityBarrel` side numbers: down, up, north, south, west, east.
fn side_of(face: [i32; 3]) -> i32 {
    match face {
        [0, -1, 0] => 0,
        [0, 1, 0] => 1,
        [0, 0, -1] => 2,
        [0, 0, 1] => 3,
        [-1, 0, 0] => 4,
        _ => 5,
    }
}

fn offer_of(id: &str) -> Option<Offer> {
    Some(match id {
        WATER_BUCKET => Offer::Bucket,
        WATER_CELL => Offer::Cell,
        WHEAT => Offer::Wheat,
        HOPS => Offer::Hops,
        SUGAR => Offer::Sugar,
        _ => return None,
    })
}

/// Sets the item in the player's main hand; None clears it.
fn hold(game: &mut Game, item: Option<ItemStack>) {
    let Some(living) = kit::player(game) else {
        return;
    };
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::MainHand, item) {
        log::error!("the held item was not changed: {error:?}");
    }
}

/// A barrel ages a tick; the block entity is saved when its state changed.
fn tick_barrel(_: &mut Game, _: [i32; 3], entity: &mut Entity) {
    let mut barrel: Barrel = machine::load(&entity.nbt).unwrap_or_default();
    let before = barrel.clone();
    barrel.tick();
    if barrel != before {
        machine::store(&mut entity.nbt, &barrel);
    }
}

struct BarrelBlock;

#[mod_api::horizon_part]
impl BlockPart for BarrelBlock {
    /// `TileEntityBarrel.rightclick` and `useTreetapOn`: a held item goes in or a treetap is set.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        let pos = event.click.pos;
        let mut barrel = load(&mut game, pos)?;
        let before = barrel.clone();
        let used = if id == TREETAP {
            let tapped = barrel.tap(side_of(event.click.hit.face));
            if tapped && !game.is_creative() {
                let rest = kit::less(&game, held, 1);
                hold(&mut game, rest);
            }
            tapped
        } else if let Some(offer) = offer_of(&id) {
            let offered = held.count() as i32;
            let sneaking = game.is_sneaking();
            let taken = {
                let mut coin = || kit::roll(&mut game, 2) == 1;
                barrel.put(offer, offered, sneaking, &mut coin)
            };
            match taken {
                Some(taken) => {
                    let rest = if offer == Offer::Bucket {
                        game.engine(&kit::made(BUCKET, 1))
                    } else {
                        kit::less(&game, held, taken as u32)
                    };
                    if !game.is_creative() {
                        hold(&mut game, rest);
                    }
                    true
                }
                None => false,
            }
        } else {
            false
        };
        if barrel != before {
            store(&mut game, pos, &barrel);
        }
        used.then_some(InteractionResult::Success)
    }

    /// `BlockBarrel.breakBlock`: a treetap comes out and the barrel stays; otherwise the barrel
    /// drops with its booze and a scaffold stays.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?;
        let pos = event.pos;
        let mut barrel = load(&mut game, pos)?;
        if barrel.treetap > 1 {
            game.pop_resource(pos, kit::made(TREETAP, 1));
            barrel.treetap = 0;
            barrel.drain(1);
            store(&mut game, pos, &barrel);
            return Some(false);
        }
        let value = barrel.meta();
        if let Some(item) = valued(&game, BARREL, value) {
            let stack = game.stack(&item);
            game.pop_resource(pos, stack);
        }
        game.set_block(pos, SCAFFOLD);
        Some(false)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BarrelBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick_barrel);
    }
}

/// The barrel item: placed on a scaffold it becomes a barrel with the item's booze.
struct BarrelItem;

#[mod_api::horizon_part]
impl ItemPart for BarrelItem {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        *event.name = Some(Text::literal(barrel::barrel_name(value_of(event.stack))));
    }

    /// `ItemBarrel.onItemUse`: the scaffold clicked becomes the barrel.
    /// Anywhere else it fails, or the game would place it as it does any block.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Fail);
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let pos = event.pos;
        if game.native_block(pos) != SCAFFOLD
            || game.native_block_property(pos, "reinforced").as_deref() == Some("true")
        {
            return Some(InteractionResult::Fail);
        }
        game.set_block(pos, BARREL);
        store(&mut game, pos, &Barrel::from_value(value_of(event.stack)));
        if !game.is_creative() {
            let rest = kit::less(&game, event.stack, 1);
            hold(&mut game, rest);
        }
        Some(InteractionResult::Success)
    }
}

struct Booze;

#[mod_api::horizon_part]
impl ItemPart for Booze {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        *event.name = Some(Text::literal(barrel::booze_name(value_of(event.stack))));
    }
}

/// `ItemBooze.onFoodEaten`, run when the mug is finished (`consumables::finished`): its effects.
pub fn drink(game: &mut Game, living: LivingRef, value: i32) {
    if let Some((hunger, saturation)) = barrel::feeds(value)
        && let Some(player) = game.player.and_then(|id| game.host.player(id))
    {
        player.feed(game.host, hunger, saturation);
    }
    let mining =
        consumables::current(game, living, Potion::Mining.key()).map_or(-1, |(_, level)| level);
    let resistance =
        consumables::current(game, living, Potion::Resistance.key()).map_or(-1, |(_, level)| level);
    let steps = {
        let mut roll = |n: u32| kit::roll(game, n);
        barrel::drink(value, mining, resistance, &mut roll)
    };
    for step in steps {
        drink_step(game, living, step);
    }
}

fn drink_step(game: &mut Game, living: LivingRef, step: Step) {
    let (potion, duration, amplifier) = match step {
        Step::Give {
            potion,
            duration,
            amplifier,
        } => (potion, duration, amplifier),
        Step::Amplify {
            potion,
            max,
            intensity,
            duration,
        } => {
            let current = consumables::current(game, living, potion.key());
            let (duration, amplifier) = barrel::amplified(current, duration, max, intensity);
            (potion, duration, amplifier)
        }
    };
    consumables::give(game, living, potion.key(), duration, amplifier);
}

/// The empty mug: filled at a barrel's treetap, from the side the treetap is in.
struct Mug;

#[mod_api::horizon_part]
impl ItemPart for Mug {
    /// `ItemMug.onItemUse`: a mug under the barrel's treetap takes a litre of booze.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let pos = event.pos;
        if game.native_block(pos) != BARREL {
            return None;
        }
        let mut barrel = load(&mut game, pos)?;
        if barrel.treetap < 2 || barrel.treetap != side_of(event.face) {
            return None;
        }
        let value = barrel.meta();
        let drawn = barrel.drain(1);
        store(&mut game, pos, &barrel);
        if !drawn {
            return None;
        }
        let booze = valued(&game, BOOZE, value)?;
        if event.stack.count() > 1 {
            let rest = kit::less(&game, event.stack, 1);
            hold(&mut game, rest);
            let Some(player) = game.player() else {
                return Some(InteractionResult::Success);
            };
            let given =
                game.host
                    .server_give_inventory_stack(player, PlayerInventoryKind::Player, &booze);
            if given.is_err() {
                let stack = game.stack(&booze);
                game.pop_resource(pos, stack);
            }
        } else {
            hold(&mut game, Some(booze));
        }
        Some(InteractionResult::Success)
    }
}
