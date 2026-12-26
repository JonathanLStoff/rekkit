//! The feed station (`TileFeedStation`): a food slot that takes food from the chests beside it, and feeds the
//! adult animals in front of it, one food per two animals. Powered, it does not feed.

use super::{machines, owner, screens};
use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::game::{Stack, face};
use rekkit_hooks::{Entity, Game, machine};

const FEED: &str = "railcraft:feed_station";
/// `MIN_FEED_INTERVAL` and `FEED_VARIANCE`: ticks between two feedings, `128 + rand(256)`.
const MIN_INTERVAL: i64 = 128;
const VARIANCE: i64 = 256;
/// `moveOneItem` runs every 32 ticks (`TileFeedStation.update`).
const MOVE_EVERY: i64 = 32;
/// Ticks of love a fed animal gets (`EntityAnimal.setInLove`).
const LOVE: i32 = 600;
/// `ANIMALS_PER_FOOD`.
const ANIMALS_PER_FOOD: u32 = 2;
/// The stack limit of the food slot.
const MOST: u32 = 64;

/// Each animal and its food tag, from the engine's `Animal.isFood` tags (the species' food tags). Piglins and
/// tadpoles are left out: they are not animals.
const ANIMALS: &[(&str, &str)] = &[
    ("minecraft:pig", "pig_food"),
    ("minecraft:cow", "cow_food"),
    ("minecraft:mooshroom", "cow_food"),
    ("minecraft:sheep", "sheep_food"),
    ("minecraft:chicken", "chicken_food"),
    ("minecraft:rabbit", "rabbit_food"),
    ("minecraft:horse", "horse_food"),
    ("minecraft:donkey", "horse_food"),
    ("minecraft:mule", "horse_food"),
    ("minecraft:llama", "llama_food"),
    ("minecraft:trader_llama", "llama_food"),
    ("minecraft:goat", "goat_food"),
    ("minecraft:sniffer", "sniffer_food"),
    ("minecraft:happy_ghast", "happy_ghast_food"),
    ("minecraft:camel", "camel_food"),
    ("minecraft:camel_husk", "camel_husk_food"),
    ("minecraft:nautilus", "nautilus_food"),
    ("minecraft:sulfur_cube", "sulfur_cube_food"),
    ("minecraft:panda", "panda_food"),
    ("minecraft:fox", "fox_food"),
    ("minecraft:wolf", "wolf_food"),
    ("minecraft:cat", "cat_food"),
    ("minecraft:ocelot", "ocelot_food"),
    ("minecraft:parrot", "parrot_food"),
    ("minecraft:bee", "bee_food"),
    ("minecraft:turtle", "turtle_food"),
    ("minecraft:armadillo", "armadillo_food"),
    ("minecraft:frog", "frog_food"),
    ("minecraft:axolotl", "axolotl_food"),
    ("minecraft:hoglin", "hoglin_food"),
    ("minecraft:strider", "strider_food"),
];

/// Whether the item is in the food tag of the animal's kind.
fn breeds(game: &Game, animal: &str, item: &str) -> bool {
    let Some(&(_, tag)) = ANIMALS.iter().find(|(kind, _)| *kind == animal) else {
        return false;
    };
    in_tag(game, item, tag)
}

/// Whether the item is in any animal's food tag.
fn is_food(game: &Game, item: &str) -> bool {
    ANIMALS.iter().any(|(_, tag)| in_tag(game, item, tag))
}

fn in_tag(game: &Game, item: &str, tag: &str) -> bool {
    let Some(key) = game.key(item) else {
        return false;
    };
    let tags = game.host.tags();
    let tag = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    tag.and_then(|tag| tags.is_in_tag(key, tag)) == Some(true)
}

#[derive(Default, ::serde::Serialize, ::serde::Deserialize)]
struct State {
    /// Ticks until the next feeding.
    feed_time: i64,
    /// Animals fed since the last food was used; one food feeds two.
    counter: u32,
}

/// Removes one item from a slot, as `InvTools.depleteItem` does.
fn take_one(game: &mut Game, slot: &mut Option<ItemStack>) {
    let Some(held) = slot.as_ref().map(|stack| game.stack(stack)) else {
        return;
    };
    *slot = if held.count <= 1 {
        None
    } else {
        game.engine(&Stack {
            item: held.item,
            count: held.count - 1,
            damage: 0,
            extra: None,
        })
    };
}

/// `TileFeedStation.moveOneItem`: one food from a chest beside the station into the food slot. The slot is the
/// block's working copy (`entity.items`), written back after the tick.
fn pull(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(slot) = entity.items.first_mut() else {
        return;
    };
    let held = slot.as_ref().map(|stack| game.stack(stack));
    if held.as_ref().is_some_and(|held| held.count >= MOST) {
        return;
    }
    for side in [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ] {
        let [dx, dy, dz] = side.offset();
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        // `item_slots` sees only a mod's own slots; a vanilla chest needs `stored`.
        for (index, slot) in game.stored(at).into_iter().enumerate() {
            let Some(item) = slot else {
                continue;
            };
            let item = game.stack(&item).item;
            if !is_food(game, &item) {
                continue;
            }
            if held.as_ref().is_some_and(|held| held.item != item) {
                return;
            }
            if game.native_extract_item(at, face(side.opposite()), index, 1) == 1 {
                let count = held.as_ref().map_or(0, |held| held.count);
                entity.items[0] = game.engine(&Stack {
                    item,
                    count: count + 1,
                    damage: 0,
                    extra: None,
                });
            }
            return;
        }
    }
}

/// Feeds one adult animal in the box in front of the station that takes the food. True when one was fed.
fn feed(game: &mut Game, pos: [i32; 3], entity: &mut Entity, state: &mut State) -> bool {
    let Some(food) = entity
        .items
        .first()
        .and_then(|slot| slot.as_ref())
        .map(|stack| game.stack(stack))
    else {
        return false;
    };
    let [x, y, z] = pos.map(f64::from);
    let (low, high) = ([x - 3.0, y - 1.0, z - 3.0], [x + 4.0, y + 4.0, z + 4.0]);
    let found = game
        .level
        .entities_in(game.host, low, high)
        .unwrap_or_default();
    for animal in found {
        let Some(kind) = animal.kind(&*game.host) else {
            continue;
        };
        let kind = kind.id(&*game.host).to_string();
        if !breeds(game, &kind, &food.item) {
            continue;
        }
        let Some(nbt) = animal.nbt(game.host) else {
            continue;
        };
        let adult = matches!(nbt.get(&"Age".into()), Some(Tag::Int(age)) if *age >= 0);
        let loving = matches!(nbt.get(&"InLove".into()), Some(Tag::Int(ticks)) if *ticks > 0);
        if !adult || loving {
            continue;
        }
        let mut love = Compound::default();
        love.insert("InLove".into(), Tag::Int(LOVE));
        animal.merge_nbt(game.host, love);
        if state.counter == 0 {
            take_one(game, &mut entity.items[0]);
        }
        state.counter = (state.counter + 1) % ANIMALS_PER_FOOD;
        return true;
    }
    false
}

/// `TileFeedStation.update`: the chests beside it are pulled from every 32 ticks, and an adult animal is fed when
/// its interval has run out and the station is not powered.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<State>(&entity.nbt).unwrap_or_default();
    let now = game.game_time();
    if now % MOVE_EVERY == 0 {
        pull(game, pos, entity);
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    if state.feed_time > 0 {
        state.feed_time -= 1;
    } else if !powered && feed(game, pos, entity, &mut state) {
        // A cheap spread of the interval; the Java's `rand` is not read.
        let jitter = (now.unsigned_abs().wrapping_mul(2_654_435_761) % VARIANCE as u64) as i64;
        state.feed_time = MIN_INTERVAL + jitter;
    }
    machine::store(&mut entity.nbt, &state);
}

pub struct FeedBlock;

#[mod_api::horizon_part]
impl BlockPart for FeedBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FeedBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        machines::ticked(host, event, tick);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        screens::sheet("feed_station").map(screens::screen)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("feed_station")
        .blocks(&["feed_station"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, FeedBlock) {
        log::error!("{FEED}: {error:?}");
    }
    if let Some(sheet) = screens::sheet("feed_station") {
        screens::container(r, "feed_station", sheet, [&[], &[], &[]]);
    }
}
