//! The world round a bee's housing, as `fo::bees` meets it.

use super::{bees_book, trees};
use fo::bees::{Land, Living, Mutation, Sort, World};
use fo::genetics::climate::{self, Humidity, Temperature};
use fo::trees::Tree;
use mod_api::*;
use rekkit_hooks::Game;
use std::time::{SystemTime, UNIX_EPOCH};

/// The biomes without rain or snow.
const DRY: [&str; 9] = [
    "desert",
    "badlands",
    "savanna",
    "nether",
    "soul_sand_valley",
    "crimson_forest",
    "warped_forest",
    "basalt_deltas",
    "the_end",
];

const ARMOUR: [&str; 4] = [
    "forestry:apiarist_hat",
    "forestry:apiarist_chest_armour",
    "forestry:apiarist_legs",
    "forestry:apiarist_boots",
];

/// Plants that take random ticks, beside those the tags name.
const PLANTS: [&str; 14] = [
    "minecraft:grass_block",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
    "minecraft:sugar_cane",
    "minecraft:cactus",
    "minecraft:nether_wart",
    "minecraft:sweet_berry_bush",
    "minecraft:cocoa",
    "minecraft:bamboo",
];

/// A housing's surroundings. `change` is what an alveary adds to the biome's temperature and rainfall.
pub struct Around<'a, 'b> {
    pub game: &'a mut Game<'b>,
    pub pos: [i32; 3],
    pub change: (f32, f32),
    pub hellish: bool,
    /// From where the bees look for the sky.
    pub sky: [i32; 3],
    /// Whose bees they are.
    pub owner: Option<u128>,
    /// The alveary's sieves.
    pub sieves: Vec<[i32; 3]>,
}

/// Whether `pos` is in a Nether biome: what `Around::hellish` is made of.
pub fn hellish(game: &Game, pos: [i32; 3]) -> bool {
    in_biome_tag(game, pos, "minecraft:is_nether") == Some(true)
}

fn in_biome_tag(game: &Game, pos: [i32; 3], tag: &str) -> Option<bool> {
    let biome = game.level.biome_at(&*game.host, pos)?;
    game.level.biome_in_tag(&*game.host, &biome, tag)
}

/// (month, day) of a day counted from 1970-01-01, in the Gregorian calendar.
fn month_day(days: u64) -> (u8, u8) {
    // Counted from 0000-03-01, so that the leap day ends a year.
    let day_of_era = (days + 719_468) % 146_097;
    let year = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    let from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    (month as u8, day as u8)
}

impl Around<'_, '_> {
    fn temperature(&self, change: f32) -> Temperature {
        if self.hellish && change >= 0.0 {
            return Temperature::Hellish;
        }
        Temperature::of(self.rainfall_and_heat().0 + change)
    }

    fn rainfall_and_heat(&self) -> (f32, f32) {
        let biome = self.game.level.biome_at(&*self.game.host, self.pos);
        biome.map_or((0.5, 0.5), |id| climate::of_biome(&id))
    }

    fn entity(&self, id: u32) -> Option<EntityRef> {
        self.game.host.entity(id)
    }

    fn entities(&self, low: [f64; 3], high: [f64; 3]) -> Vec<EntityRef> {
        let found = self.game.level.entities_in(&*self.game.host, low, high);
        found.unwrap_or_default()
    }

    fn living_entity(&self, id: u32) -> Option<LivingRef> {
        self.game.host.living(self.entity(id)?)
    }

    fn worn(&self, living: LivingRef) -> u8 {
        let slots = [
            EquipmentSlot::Head,
            EquipmentSlot::Chest,
            EquipmentSlot::Legs,
            EquipmentSlot::Feet,
        ];
        let worn = slots.into_iter().filter(|&slot| {
            let item = living.equipment(&*self.game.host, slot);
            item.is_some_and(|item| ARMOUR.contains(&self.game.stack(&item).item.as_str()))
        });
        worn.count() as u8
    }

    fn state(&self, pos: [i32; 3]) -> Option<BlockState> {
        self.game.level.block_state(&*self.game.host, pos)
    }
}

impl World for Around<'_, '_> {
    fn pos(&self) -> [i32; 3] {
        self.pos
    }

    fn climate(&self) -> (Temperature, Humidity) {
        let wet = self.rainfall_and_heat().1 + self.change.1;
        (self.temperature(self.change.0), Humidity::of(wet))
    }

    fn biome_climate(&self) -> (Temperature, Humidity) {
        let wet = self.rainfall_and_heat().1;
        (self.temperature(0.0), Humidity::of(wet))
    }

    fn biome_is(&self, land: Land) -> bool {
        let tag = match land {
            Land::Forest => "minecraft:is_forest",
            Land::Plains => "c:is_plains",
            Land::Nether => "minecraft:is_nether",
        };
        in_biome_tag(self.game, self.pos, tag).unwrap_or_else(|| {
            let biome = self.game.level.biome_at(&*self.game.host, self.pos);
            land == Land::Plains
                && matches!(
                    biome.as_deref(),
                    Some("minecraft:plains" | "minecraft:sunflower_plains")
                )
        })
    }

    fn is_day(&self) -> bool {
        (0..13_000).contains(&self.game.native_day_time().rem_euclid(24_000))
    }

    fn raining(&self) -> bool {
        let biome = self.game.level.biome_at(&*self.game.host, self.pos);
        self.game.native_weather().0 > 0.2
            && biome.is_some_and(|id| !DRY.iter().any(|dry| id.contains(dry)))
    }

    /// The light just above the housing, the sky's or a block's.
    fn block_light(&self) -> i32 {
        let [x, y, z] = self.pos;
        let (block, sky) = self.game.native_light([x, y + 1, z]);
        // By day the sky's light, at night a tenth of it, as the world's own light value.
        let sky = i32::from(sky) - if self.is_day() { 0 } else { 11 };
        sky.max(i32::from(block))
    }

    fn sees_sky(&self) -> bool {
        let dimension = self.game.level.dimension_id();
        matches!(dimension, "minecraft:the_nether" | "minecraft:the_end") || self.open_sky(self.sky)
    }

    fn time(&self) -> i64 {
        self.game.game_time()
    }

    fn date(&self) -> (u8, u8) {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        month_day(since.map_or(0, |since| since.as_secs() / 86_400))
    }

    fn block(&self, pos: [i32; 3]) -> String {
        self.game.native_block(pos)
    }

    fn is_housing(&self, pos: [i32; 3]) -> bool {
        let id = self.game.native_block(pos);
        matches!(id.as_str(), "forestry:apiary" | "forestry:bee_house")
            || id.starts_with("forestry:alveary_")
    }

    fn find_flower(&self, kind: &str, low: [i32; 3], high: [i32; 3]) -> Option<[i32; 3]> {
        // The area is large and holds few kinds of block: each is judged once.
        let mut judged: Vec<(BlockKey, bool)> = Vec::new();
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    let pos = [x, y, z];
                    if !self.game.is_loaded(pos) {
                        continue;
                    }
                    let Some(key) = self.game.level.block(&*self.game.host, pos) else {
                        continue;
                    };
                    let known = judged.iter().find(|(block, _)| *block == key);
                    let flower = match known {
                        Some(&(_, flower)) => flower,
                        None => {
                            let id = key.id(&*self.game.host);
                            let flower = fo::bees::flowers::accepts(kind, &id);
                            judged.push((key, flower));
                            flower
                        }
                    };
                    if flower {
                        return Some(pos);
                    }
                }
            }
        }
        None
    }

    fn researched(&self, mutation: &Mutation) -> bool {
        let host = &*self.game.host;
        self.owner
            .is_some_and(|owner| bees_book::researched(host, owner, mutation))
    }

    fn discovered(&mut self, mutation: &Mutation) {
        if let Some(owner) = self.owner {
            bees_book::discover(&*self.game.host, owner, mutation);
        }
    }

    fn pollen_at(&mut self, pos: [i32; 3]) -> Option<Tree> {
        trees::pollen_at(self.game, pos)
    }

    fn pollinate(&mut self, pos: [i32; 3], pollen: &Tree) -> bool {
        trees::pollinate(self.game, pos, pollen)
    }

    /// `InventoryAlvearySieve.storePollenStack`: into the first empty slot, while there is silk.
    fn sift(&mut self, pollen: &Tree) -> bool {
        let stack = trees::tree_item("forestry:pollen_fertile", pollen, 1);
        let stack = self.game.engine(&stack);
        stack.is_some()
            && self.sieves.iter().any(|&at| {
                self.game.item_slot(at, 4).is_some()
                    && (0..4)
                        .find(|&slot| self.game.item_slot(at, slot).is_none())
                        .is_some_and(|slot| self.game.set_item_slot(at, slot, stack.clone()))
            })
    }

    fn living(&mut self, low: [f64; 3], high: [f64; 3]) -> Vec<Living> {
        let host: &dyn ServerHost = &*self.game.host;
        let living = self.entities(low, high).into_iter().filter_map(|entity| {
            let living = host.living(entity)?;
            let pos = entity.position(host)?;
            let kind = entity.kind(host);
            let sort = if living.player(host).is_some() {
                Sort::Player
            } else if kind.and_then(|kind| kind.category(host)) == Some(MobCategory::Monster) {
                Sort::Monster
            } else if kind.is_some_and(|kind| kind.id(host) == "minecraft:cow") {
                Sort::Cow
            } else {
                Sort::Other
            };
            Some(Living {
                id: entity.id(),
                sort,
                armour: self.worn(living),
                pos,
            })
        });
        living.collect()
    }

    fn hurt(&mut self, id: u32, amount: f32, cause: &'static str) {
        let Some(entity) = self.entity(id) else {
            return;
        };
        // The mod's own damage type ("bee.end" is forestry:bee_end), or the plain one without its file.
        let own = format!("forestry:{}", cause.replace('.', "_"));
        let host = &mut *self.game.host;
        if entity.hurt(host, &own, amount, None, None).is_none() {
            entity.hurt(host, "minecraft:generic", amount, None, None);
        }
    }

    fn ignite(&mut self, id: u32, seconds: i32) {
        let Some(entity) = self.entity(id) else {
            return;
        };
        let nbt = entity.nbt(self.game.host);
        let burning = match nbt.as_ref().and_then(|nbt| nbt.get(&"Fire".into())) {
            Some(Tag::Short(ticks)) => i32::from(*ticks),
            _ => 0,
        };
        // A longer fire is left as it is.
        let ticks = seconds.saturating_mul(20);
        if ticks > burning {
            entity.set_remaining_fire_ticks(self.game.host, ticks);
        }
    }

    fn potion(&mut self, id: u32, effect: &'static str, ticks: i32) {
        let Some(key) = self.game.host.effect_key(effect) else {
            return;
        };
        if let Some(living) = self.living_entity(id) {
            let effect = ActiveEffect::new(key, ticks, 0, false, true, true);
            living.add_effect(self.game.host, &effect);
        }
    }

    fn experience(&mut self, id: u32, points: i32) {
        let living = self.living_entity(id);
        let player = living.and_then(|living| living.player(&*self.game.host));
        if let (Some(player), Ok(points)) = (player, u32::try_from(points)) {
            player.give_experience_points(self.game.host, points);
        }
    }

    fn repel(&mut self, _id: u32) {
        // Needs `EntityRef::add_avoid_player_goal`: the engine adds goals to a mod's own mobs only.
    }

    fn become_mooshroom(&mut self, id: u32) {
        let Some(entity) = self.entity(id) else {
            return;
        };
        let pos = entity.position(&*self.game.host);
        let (Some(pos), Some(was)) = (pos, entity.nbt(self.game.host)) else {
            return;
        };
        let mut nbt = Compound::default();
        for key in ["Rotation", "Health", "Age", "CustomName"] {
            if let Some(value) = was.get(&key.into()) {
                nbt.insert(key.into(), value.clone());
            }
        }
        let dimension = self.game.level.dimension_id();
        let made = self
            .game
            .host
            .summon(dimension, "minecraft:mooshroom", pos, nbt);
        // shortcut: no burst particle
        if made.is_some() {
            entity.discard(self.game.host);
        }
    }

    fn dropped(&mut self, low: [f64; 3], high: [f64; 3]) -> Vec<(u32, String, [f64; 3])> {
        let host: &dyn ServerHost = &*self.game.host;
        let items = self.entities(low, high).into_iter().filter_map(|entity| {
            let stack = host.item_entity(entity)?.stack(host)?;
            let item = self.game.stack(&stack).item;
            Some((entity.id(), item, entity.position(host)?))
        });
        items.collect()
    }

    fn take_one(&mut self, id: u32) -> bool {
        let Some(entity) = self.entity(id) else {
            return false;
        };
        let Some(item) = self.game.host.item_entity(entity) else {
            return false;
        };
        let Some(stack) = item.stack(&*self.game.host) else {
            return false;
        };
        let mut left = self.game.stack(&stack);
        if left.count <= 1 {
            entity.discard(self.game.host);
            return true;
        }
        left.count -= 1;
        let Some(left) = self.game.engine(&left) else {
            return false;
        };
        item.set_stack(self.game.host, left).is_ok()
    }

    fn spawn(&mut self, mob: &'static str, at: [f64; 3]) {
        let dimension = self.game.level.dimension_id();
        let _ = self
            .game
            .host
            .summon(dimension, mob, at, Compound::default());
    }

    fn explode(&mut self, at: [f64; 3], force: f32) {
        let level = self.game.level;
        // The original's blast breaks no blocks.
        let _ = level.explode(
            self.game.host,
            None,
            at,
            force,
            false,
            ExplosionInteraction::None,
            ExplosionSettings::default(),
        );
    }

    fn sound(&mut self, sound: &'static str, volume: f32) {
        self.game
            .play_sound(sound, self.pos.map(f64::from), volume, 0.7);
    }

    fn set_block(&mut self, pos: [i32; 3], block: &str) -> bool {
        // Snow on snow piles one layer on, to seven or eight as the original.
        if block == "minecraft:snow" && self.game.native_block(pos) == block {
            let layers = self.game.native_block_property(pos, "layers");
            let layers = layers.and_then(|layers| layers.parse::<u8>().ok());
            return layers.filter(|&layers| layers < 8).is_some_and(|layers| {
                let more = (layers + 1).to_string();
                self.game.native_set_block_property(pos, "layers", &more)
            });
        }
        self.game.set_block(pos, block)
    }

    fn is_replaceable(&self, pos: [i32; 3]) -> bool {
        let state = self.state(pos);
        let states = self.game.host.block_states();
        state.and_then(|state| states.replaceable(state)) == Some(true)
    }

    fn solid_top(&self, pos: [i32; 3]) -> bool {
        let sturdy = self.game.level.block_face_sturdy(
            &*self.game.host,
            pos,
            BlockFace::Up,
            SupportType::Full,
        );
        sturdy == Some(true)
    }

    fn hardness(&self, pos: [i32; 3]) -> f32 {
        let state = self.state(pos);
        let states = self.game.host.block_states();
        // An unknown block counts as unbreakable.
        state
            .and_then(|state| states.destroy_speed(state))
            .unwrap_or(-1.0)
    }

    fn open_sky(&self, pos: [i32; 3]) -> bool {
        self.game.level.can_see_sky(&*self.game.host, pos) == Some(true)
    }

    fn highest(&self) -> i32 {
        let (lowest, height) = self.game.native_world_height();
        lowest + height
    }

    fn hurry(&mut self, pos: [i32; 3]) -> bool {
        let Some(key) = self.game.level.block(&*self.game.host, pos) else {
            return false;
        };
        let tags = ["minecraft:crops", "minecraft:saplings", "minecraft:flowers"];
        let plant = PLANTS.contains(&key.id(&*self.game.host).as_str())
            || tags
                .iter()
                .any(|tag| self.game.host.block_in_tag(key, tag) == Some(true));
        if plant {
            // shortcut: the random tick comes now, not in five ticks, until a hook can schedule one
            self.game.level.block_random_tick(self.game.host, pos);
        }
        plant
    }

    fn grow_mushroom(&mut self, _: [i32; 3]) -> bool {
        // Needs `LevelRef::place_feature`: no server call grows a huge mushroom, so it stays small.
        false
    }
}
