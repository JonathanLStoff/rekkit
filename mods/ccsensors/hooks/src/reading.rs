//! What the sensor cards read of the world, for `sensors::reading`: the World, Inventory and
//! Proximity cards, and through `machines` the cards of other mods. Nothing here loads a chunk.
//!
//! To read: `Reader { world: &mut Surroundings { host }, max_range: settings::max_sensor_range() }`.

use crate::machines;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use sensors::calls::Value;
use sensors::reading::{Block, Entity, Player, World};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// From this much rain a year a biome is humid.
const HUMID: f32 = 0.85;
/// Below this temperature it snows.
const SNOW: f32 = 0.15;
/// The game's own chance for more creatures, the same in every biome.
const CREATURE_CHANCE: f64 = 0.1;
/// The sky darker than this is night.
const NIGHT: i32 = 4;

/// The open world, on the server.
pub struct Surroundings<'a> {
    pub host: &'a mut dyn ServerHost,
}

/// The level, whether it is the one that ticks now (the engine tells less of the others), the
/// middle and the range.
type Place = (LevelRef, bool, [i32; 3], i32);

/// What was found this tick: a program may ask many times in one, and a look walks every entity.
#[derive(Default)]
struct Seen {
    time: i64,
    blocks: HashMap<Place, Vec<Block>>,
    entities: HashMap<Place, Vec<Entity>>,
    /// Animals and hostile mobs of a level.
    mobs: HashMap<(LevelRef, bool), Option<[i32; 2]>>,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

/// What was found in the tick `time`, locked: never touch the level while you hold it.
fn seen(time: i64) -> MutexGuard<'static, Option<Seen>> {
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if seen.as_ref().is_none_or(|seen| seen.time != time) {
        *seen = Some(Seen {
            time,
            ..Seen::default()
        });
    }
    seen
}

impl Surroundings<'_> {
    fn game(&mut self, dimension: &str) -> Option<Game<'_>> {
        let level = self.host.level(dimension)?;
        Some(Game::at(&mut *self.host, level))
    }
}

impl World for Surroundings<'_> {
    fn has_mod(&self, id: &str) -> bool {
        self.host.is_loaded(id)
    }

    fn blocks(&mut self, dimension: &str, center: [i32; 3], range: i32) -> Vec<Block> {
        let Some(mut game) = self.game(dimension) else {
            return Vec::new();
        };
        let time = game.game_time();
        let place = (game.level, game.level.in_place(&*game.host), center, range);
        if let Some(found) = seen(time).as_ref().and_then(|seen| seen.blocks.get(&place)) {
            return found.clone();
        }
        let found = blocks(&mut game, center, range);
        if let Some(seen) = seen(time).as_mut() {
            seen.blocks.insert(place, found.clone());
        }
        found
    }

    fn entities(&mut self, dimension: &str, corner: [i32; 3], range: i32) -> Vec<Entity> {
        let Some(game) = self.game(dimension) else {
            return Vec::new();
        };
        let time = game.game_time();
        let place = (game.level, game.level.in_place(&*game.host), corner, range);
        if let Some(found) = seen(time)
            .as_ref()
            .and_then(|seen| seen.entities.get(&place))
        {
            return found.clone();
        }
        let found = entities(&game, corner, range);
        if let Some(seen) = seen(time).as_mut() {
            seen.entities.insert(place, found.clone());
        }
        found
    }

    fn slots(
        &mut self,
        dimension: &str,
        place: [i32; 3],
    ) -> Vec<Option<rekkit_core::inventory::ItemStack>> {
        let Some(mut game) = self.game(dimension) else {
            return Vec::new();
        };
        slots(&mut game, place)
            .iter()
            .map(|stack| Some(bridge::stack(&game.stack(stack.as_ref()?))))
            .collect()
    }

    fn values(&mut self, dimension: &str, block: &Block, keys: &[&str]) -> Vec<Value> {
        let Some(mut game) = self.game(dimension) else {
            return vec![Value::Nil; keys.len()];
        };
        machines::values(&mut game, &block.id, block.place, keys)
    }

    fn surroundings(&mut self, dimension: &str, place: [i32; 3], keys: &[&str]) -> Vec<Value> {
        let game = self.game(dimension);
        keys.iter()
            .map(|key| {
                game.as_ref()
                    .and_then(|game| around(game, place, key))
                    .unwrap_or(Value::Nil)
            })
            .collect()
    }
}

fn blocks(game: &mut Game<'_>, center: [i32; 3], range: i32) -> Vec<Block> {
    let low = center.map(|at| at - range);
    // The engine leaves the upper bound out.
    let high = center.map(|at| at + range + 1);
    game.level
        .block_entities(&*game.host, low, high)
        .unwrap_or_default()
        .into_iter()
        .map(|found| {
            let place = found.pos;
            let (container, partner) = container(game, place);
            Block {
                id: game.native_block(place),
                place,
                container,
                partner,
            }
        })
        .collect()
}

/// Whether the block entity at `place` holds items in slots, and its other half if it has one.
fn container(game: &mut Game<'_>, place: [i32; 3]) -> (bool, Option<[i32; 3]>) {
    if game
        .host
        .block_entity(game.level, place)
        .is_some_and(|entity| entity.item_slot(&*game.host, 0).is_ok())
    {
        return (true, None);
    }
    let Some(items) = game.level.capability(game.host, &ITEMS, place, None) else {
        return (false, None);
    };
    let size = items.size(game.host);
    let partner = (0..size).find_map(|slot| {
        let at = items.backing(game.host, slot)?.pos;
        // Another mod's block may lend out the slots of a block that is no half of it.
        (beside(at, place) && game.native_block(at) == game.native_block(place)).then_some(at)
    });
    (size > 0, partner)
}

/// The slots at `place` alone: the engine gives those of both halves of a double chest.
fn slots(game: &mut Game<'_>, place: [i32; 3]) -> Vec<Option<ItemStack>> {
    if !game.is_loaded(place) {
        return Vec::new();
    }
    let (_, partner) = container(game, place);
    let mut stored = game.stored(place);
    if partner.is_some()
        && let Some(items) = game.level.capability(game.host, &ITEMS, place, None)
    {
        let mut slot = 0;
        stored.retain(|_| {
            let backing = items.backing(game.host, slot);
            slot += 1;
            backing.map(|backing| backing.pos) != partner
        });
    }
    stored
}

/// Whether the two touch at a side, on the same height.
fn beside(a: [i32; 3], b: [i32; 3]) -> bool {
    a[1] == b[1] && a[0].abs_diff(b[0]) + a[2].abs_diff(b[2]) == 1
}

fn entities(game: &Game<'_>, corner: [i32; 3], range: i32) -> Vec<Entity> {
    let host = &*game.host;
    let low = corner.map(|at| f64::from(at - range));
    let high = corner.map(|at| f64::from(at + range));
    game.level
        .entities_in(host, low, high)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entity| {
            let living = host.living(entity);
            let health = living.and_then(|living| {
                Some((
                    f64::from(living.health(host)?),
                    f64::from(living.max_health(host)?),
                ))
            });
            let player = living.and_then(|living| {
                let player = living.player(host)?;
                Some(Player {
                    name: player.name(host)?.to_string(),
                    level: player
                        .experience(host)
                        .map_or(0, |experience| experience.level),
                    armor: living
                        .attribute_value(host, "minecraft:armor")
                        .unwrap_or(0.0) as i32,
                    held: living
                        .equipment(host, EquipmentSlot::MainHand)
                        .map(|stack| bridge::stack(&game.stack(&stack))),
                })
            });
            Some(Entity {
                id: entity.id().cast_signed(),
                kind: entity.kind(host)?.id(host).to_string(),
                place: entity.position(host)?,
                health,
                player,
            })
        })
        .collect()
}

/// The animals and the hostile mobs of the whole level.
fn mobs(game: &Game<'_>) -> Option<[i32; 2]> {
    let host = &*game.host;
    let time = game.game_time();
    let key = (game.level, game.level.in_place(host));
    if let Some(&found) = seen(time).as_ref().and_then(|seen| seen.mobs.get(&key)) {
        return found;
    }
    let found = game.level.all_entities(host).map(|all| {
        let mut count = [0, 0];
        for entity in all {
            match entity.classification(host) {
                Some(MobCategory::Creature | MobCategory::Axolotls) => count[0] += 1,
                Some(MobCategory::Monster) => count[1] += 1,
                _ => {}
            }
        }
        count
    });
    if let Some(seen) = seen(time).as_mut() {
        seen.mobs.insert(key, found);
    }
    found
}

/// One key of the World card for the sensor at `place`.
fn around(game: &Game<'_>, place: [i32; 3], key: &str) -> Option<Value> {
    let (host, level) = (&*game.host, game.level);
    // The biome of the sensor's own column (Q5).
    let biome = || level.biome_at(host, place);
    let climate = || level.biome_properties(host, &biome()?);
    Some(match key {
        "SeaLevel" => level.sea_level(host)?.into(),
        "AnimalCount" => mobs(game)?[0].into(),
        "MobCount" => mobs(game)?[1].into(),
        "PlayerCount" => (level.online_players(host)?.len() as i32).into(),
        "LightLevel" => {
            let (block, sky) = game.native_light(place);
            let sky = i32::from(sky) - level.get_sky_darken(host)?;
            sky.max(i32::from(block)).into()
        }
        "RainStrength" => f64::from(game.native_weather().0).into(),
        "isRaining" => level.is_raining(host)?.into(),
        "isDaytime" => (!level.dimension_type(host)?.has_fixed_time
            && level.get_sky_darken(host)? < NIGHT)
            .into(),
        "isThunderStorm" => level.is_thundering(host)?.into(),
        "SensorHeight" => {
            let [x, _, z] = place;
            let chunk = level.chunk_ref(host, [x >> 4, z >> 4])?;
            let heights = chunk.heightmap(host, Heightmap::MotionBlocking)?;
            i32::from(*heights.get(((x & 15) + (z & 15) * 16) as usize)?).into()
        }
        "BiomeName" => {
            let id = biome()?;
            id.split_once(':').map_or(&*id, |(_, path)| path).into()
        }
        "BiomeTemperature" => f64::from(climate()?.temperature).into(),
        "BiomeRainfall" => f64::from(climate()?.downfall).into(),
        "hasSnow" => {
            let climate = climate()?;
            (climate.has_precipitation && climate.temperature < SNOW).into()
        }
        "CreatureSpawnChance" => {
            biome()?;
            CREATURE_CHANCE.into()
        }
        "isHighHumidity" => (climate()?.downfall > HUMID).into(),
        _ => return None,
    })
}
