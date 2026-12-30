use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use blood_rust::alchemy::effects::{READ, VANILLA};
use blood_rust::reagent::Reagent;
use blood_rust::world::{Act, Active, Animal, Body, Budget, Cell, Class, Owner, Pos, Slot, View};
use mod_api::*;
use rekkit_core::fluid::{FluidStack as CoreFluid, FluidTank};
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_core::side::Direction as Face;
use rekkit_hooks::game::{self, Stack};
use rekkit_hooks::{Game, bridge, component_text};

use super::{
    altar, config, meteor, network, omega, reagent, ritual, sigils_two, spectral, village,
};

const BODY_SIZE: [f64; 3] = [0.6, 1.8, 0.6];

const LIFE_ESSENCE: &str = "blood_rust:life_essence";
const WATER: &str = "minecraft:water";
const SPECTRAL_CONTAINER: &str = "blood_rust:spectral_container";

const CONTAINER_TICKS: &str = "ticksRemaining";

const OWNER_ENTRIES: [&str; 2] = ["owner", "owner_name"];

const PARTICLE_NAMES: [&str; 11] = [
    "explosion",
    "smoke",
    "portal",
    "enchant",
    "witch",
    "heart",
    "entity_effect",
    "dust",
    "flame",
    "poof",
    "enchanted_hit",
];

static PARTICLES: OnceLock<Vec<(&'static str, ParticleKey)>> = OnceLock::new();

const LEAST: Budget = Budget {
    cells: 4096,
    blocks: 256,
};

static POOL: Mutex<Option<(i64, Budget)>> = Mutex::new(None);

pub(super) fn with_budget<R>(now: i64, f: impl FnOnce(&mut Budget) -> R) -> R {
    let left = |pool: &Option<(i64, Budget)>| match pool {
        Some((tick, left)) if *tick == now => *left,
        _ => Budget::default(),
    };
    let before = POOL.lock().map_or_else(|_| LEAST, |pool| left(&pool));
    let given = Budget {
        cells: before.cells.max(LEAST.cells),
        blocks: before.blocks.max(LEAST.blocks),
    };
    let mut budget = given;
    let out = f(&mut budget);

    if let Ok(mut pool) = POOL.lock() {
        let left = left(&pool);
        *pool = Some((
            now,
            Budget {
                cells: left.cells.saturating_sub(given.cells - budget.cells),
                blocks: left.blocks.saturating_sub(given.blocks - budget.blocks),
            },
        ));
    }
    out
}

pub fn register(r: &mut dyn Registrar) {
    let particles: Vec<(&'static str, ParticleKey)> = PARTICLE_NAMES
        .iter()
        .map(|&name| (name, r.particle_key(&format!("minecraft:{name}"))))
        .collect();
    PARTICLES.get_or_init(|| particles);
}

const STAND_IN: u128 = 0x626c_6f6f_646d_6167_8000_0000_0000_0001;

pub struct Engine<'a> {
    game: Game<'a>,
}

pub fn view<'a>(host: &'a mut dyn ServerHost, level: LevelRef) -> Engine<'a> {
    Engine {
        game: Game::at(host, level),
    }
}

impl View for Engine<'_> {
    fn block(&self, pos: Pos) -> Option<Cell> {
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        let state = level.block_state(host, pos)?;
        let states = host.block_states();
        let fluid = level.fluid_state(host, pos);
        Some(Cell {
            id: state.block().id(host).to_string(),
            state: host
                .block_state_string(state)
                .map_or_else(BTreeMap::new, |text| state_properties(&text)),
            hardness: states.destroy_speed(state).unwrap_or(-1.0),
            resistance: states.explosion_resistance(state).unwrap_or(0.0),
            replaceable: states.replaceable(state).unwrap_or(false),
            fluid: fluid.as_ref().is_some_and(|f| !f.is_empty()),
            source: fluid.as_ref().is_some_and(|f| f.is_source()),
            block_entity: host.block_entity(level, pos).is_some(),
        })
    }

    fn random(&mut self) -> f64 {
        const STEPS: u32 = 1 << 24;
        f64::from(roll(&mut self.game, STEPS)) / f64::from(STEPS)
    }

    fn light(&self, pos: Pos) -> Option<u8> {
        if !self.game.is_loaded(pos) {
            return None;
        }
        let (block, sky) = self.game.native_light(pos);
        Some(block.max(sky))
    }

    fn height(&self) -> (i32, i32) {
        let (low, tall) = self.game.native_world_height();
        (low, low + tall)
    }

    fn open_sky(&self, pos: Pos) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        level.can_see_sky(host, pos) == Some(true) && level.is_raining(host) == Some(false)
    }

    fn sees_sky(&self, pos: Pos) -> bool {
        self.game.level.can_see_sky(&*self.game.host, pos) == Some(true)
    }

    fn demon_blood(&self, pos: Pos) -> bool {
        altar::demon_blood(&self.game, pos)
    }

    fn day_time(&self) -> i64 {
        self.game.native_day_time()
    }

    fn bodies(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body> {
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        level
            .entities_in(host, min, max)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|entity| body(host, entity))
            .collect()
    }

    fn face_slots(&mut self, pos: Pos, side: Face) -> Option<Vec<(u32, CoreStack)>> {
        if !self.game.is_loaded(pos) {
            return None;
        }
        let slots = self.game.native_container_slots(pos, game::face(side))?;
        Some(
            slots
                .into_iter()
                .filter_map(|view| {
                    let stack = core(&self.game, &view.stack?);
                    Some((u32::try_from(view.slot).ok()?, stack))
                })
                .collect(),
        )
    }

    fn table_working(&self, pos: Pos) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        let data = host
            .block_entity(self.game.level, pos)
            .and_then(|entity| entity.data(host));
        matches!(
            data.as_ref().and_then(|nbt| nbt.get(&"Progress".into())),
            Some(Tag::Int(progress)) if *progress > 0
        )
    }

    fn inventory(&mut self, pos: Pos) -> Option<Vec<Slot>> {
        let slots = self.game.stored(pos);
        if slots.is_empty() {
            return None;
        }
        Some(
            slots
                .into_iter()
                .map(|slot| slot.map(|s| core(&self.game, &self.game.stack(&s))))
                .collect(),
        )
    }

    fn tank(&mut self, pos: Pos) -> Option<FluidTank> {
        if !self.game.is_loaded(pos) {
            return None;
        }
        let level = self.game.level;
        let host = &mut *self.game.host;
        let tanks = level.capability(host, &FLUIDS, pos, None::<Direction>)?;
        let count = tanks.size(host);
        if count == 0 {
            return None;
        }
        let index = (0..count).find(|&i| tanks.amount(host, i) > 0).unwrap_or(0);
        let amount = tanks.amount(host, index);
        let held = tanks.resource(host, index);

        let resource = match held.clone() {
            Some(resource) => resource,
            None => FluidResource::of(&FluidStack::new(host.fluid_key("minecraft:water")?, 1)),
        };
        let mut capacity = tanks.capacity(host, index, &resource);

        if capacity == 0 && held.is_none() {
            let life = FluidStack::new(host.fluid_key(LIFE_ESSENCE)?, 1);
            capacity = tanks.capacity(host, index, &FluidResource::of(&life));
        }
        let mut tank = FluidTank::new(capacity);
        tank.contents = held
            .filter(|_| amount > 0)
            .and_then(|r| r.fluid().key())
            .map(|key| CoreFluid::new(key.id(host), amount));
        Some(tank)
    }

    fn food(&self, item: &str) -> Option<(i32, f32)> {
        let host: &dyn ServerHost = &*self.game.host;
        let Tag::Compound(food) =
            host.item_default_component(self.game.key(item)?, "minecraft:food")?
        else {
            return None;
        };
        let number = |key: &str| match food.get(&key.into())? {
            Tag::Int(v) => Some(f64::from(*v)),
            Tag::Long(v) => Some(*v as f64),
            Tag::Float(v) => Some(f64::from(f32::from_bits(*v))),
            Tag::Double(v) => Some(f64::from_bits(*v)),
            _ => None,
        };
        Some((number("nutrition")? as i32, number("saturation")? as f32))
    }

    fn saturation(&self, body: u32) -> Option<f32> {
        let host: &dyn ServerHost = &*self.game.host;
        Some(player_of(host, body)?.food(host)?.saturation)
    }

    fn craft(&self, grid: &[Slot]) -> Option<(CoreStack, Vec<Slot>)> {
        let grid: Vec<Option<Stack>> = grid
            .iter()
            .map(|slot| slot.as_ref().map(bridge::engine_stack))
            .collect();
        let (made, kept) = self.game.craft(&grid)?;
        let kept = kept.into_iter().map(|s| Some(core(&self.game, &s?)));
        Some((core(&self.game, &made), kept.collect()))
    }

    fn block_of_item(&self, item: &str) -> Option<String> {
        let host: &dyn ServerHost = &*self.game.host;
        let block = host.item_block(self.game.key(item)?)?;
        Some(block.id(host).to_string())
    }

    fn dust(&self, block: &str) -> Option<String> {
        let host: &dyn ServerHost = &*self.game.host;
        let cfg = config::get();
        let tags = host.tags();
        let ores = tags.item_tags(self.game.key(block)?)?;
        let ores = ores.into_iter().filter_map(|tag| tags.name(tag));
        ores.map(|name| name.to_string()).find_map(|name| {
            let kind = name.strip_prefix("c:ores/")?;
            let mut allowed = cfg.allowed_crushed_ores.iter();
            allowed.find(|ore| kind.contains(&ore.to_lowercase()))?;
            let dusts = Identifier::parse(&format!("c:dusts/{kind}")).ok()?;
            let dust = tags.items(tags.key(&dusts)?)?.into_iter().next()?;
            Some(self.game.item_id(dust))
        })
    }

    fn reagents(&mut self, pos: Pos) -> Vec<(Reagent, u32)> {
        reagent::amounts(&mut self.game, pos)
    }

    fn animal(&mut self, body: u32) -> Option<Animal> {
        let entity = self.game.host.entity(body)?;
        let nbt = entity.nbt(self.game.host)?;
        let int = |key: &str| match nbt.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value),
            _ => None,
        };
        Some(Animal {
            age: int("Age")?,
            in_love: int("InLove"),
        })
    }

    fn bound_owner(&self, stack: &CoreStack) -> Option<Owner> {
        let stack = self.game.engine(&bridge::engine_stack(stack))?;
        network::owner_of(&stack).map(|binding| binding.owner)
    }

    fn item(&self, body: u32) -> Option<CoreStack> {
        let host: &dyn ServerHost = &*self.game.host;
        let stack = host.item_entity(host.entity(body)?)?.stack(host)?;
        Some(core(&self.game, &self.game.stack(&stack)))
    }

    fn custom_data(&self, stack: &CoreStack, key: &str) -> Option<String> {
        bridge::custom_data_text(stack.extra.as_deref()).remove(key)
    }

    fn young(&mut self, body: u32) -> bool {
        let Some(nbt) = self
            .game
            .host
            .entity(body)
            .and_then(|entity| entity.nbt(self.game.host))
        else {
            return false;
        };
        matches!(nbt.get(&"Age".into()), Some(Tag::Int(age)) if *age < 0)
            || matches!(nbt.get(&"IsBaby".into()), Some(Tag::Byte(baby)) if *baby != 0)
    }

    fn solid_face(&self, pos: Pos, face: Face) -> bool {
        let face = match face {
            Face::Down => BlockFace::Down,
            Face::Up => BlockFace::Up,
            Face::North => BlockFace::North,
            Face::South => BlockFace::South,
            Face::West => BlockFace::West,
            Face::East => BlockFace::East,
        };
        let host: &dyn ServerHost = &*self.game.host;
        self.game
            .level
            .block_face_sturdy(host, pos, face, SupportType::Full)
            == Some(true)
    }

    fn creative(&self, body: u32) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        player_of(host, body).and_then(|player| player.is_creative(host)) == Some(true)
    }

    fn may_change(&mut self, owner: Owner, pos: Pos) -> bool {
        if !self.block(pos).is_some_and(|cell| cell.hardness >= 0.0) {
            return false;
        }
        let level = self.game.level;
        if let Some(player) = self.game.host.player(owner.0) {
            let host: &dyn ServerHost = &*self.game.host;
            return player.may_build(host) == Some(true)
                && player.may_interact(host, pos) == Some(true);
        }

        self.game
            .host
            .fake_player(level, STAND_IN, "[BloodMagic]")
            .is_some_and(|player| player.may_interact(&*self.game.host, pos) == Some(true))
    }
}

pub(super) fn body(host: &dyn ServerHost, entity: EntityRef) -> Option<Body> {
    let pos = entity.position(host)?;
    let size = entity
        .bounding_box(host)
        .map_or(BODY_SIZE, |[lo, hi]| std::array::from_fn(|a| hi[a] - lo[a]));
    let kind = entity.kind(host).map(|k| k.id(host)).unwrap_or_default();
    let undead = host.entity_type_in_tag(&kind, "minecraft:undead");
    let living = host.living(entity);
    let player = living.and_then(|living| living.player(host));
    let class = if host.item_entity(entity).is_some() {
        Class::Item
    } else if player.is_some() {
        Class::Player
    } else if living.is_some() {
        Class::Mob
    } else {
        Class::Other
    };
    let health = living.and_then(|living| living.health(host)).unwrap_or(0.0);
    let max_health = living
        .and_then(|living| living.max_health(host))
        .unwrap_or(health);
    let motion = entity.velocity(host).unwrap_or_default();
    let fall = entity.fall_distance(host).unwrap_or(0.0) as f32;
    let air = entity.air_supply(host).unwrap_or(0);
    let effects = living
        .and_then(|living| living.effects(host))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|effect| rule_effect(host, effect))
        .collect();
    Some(Body {
        motion,
        fall,
        air,
        effects,
        id: entity.id(),
        kind,
        class,
        undead,
        fire_immune: entity.fire_immune(host) == Some(true),
        pos,
        size,
        health,
        max_health,
        owner: player.map(|player| Owner(player.uuid())),
        age: entity
            .tick_count(host)
            .and_then(|ticks| u32::try_from(ticks).ok())
            .unwrap_or(0),
    })
}

fn damage_id(cause: &'static str) -> &'static str {
    match cause {
        "player" => "minecraft:player_attack",
        "drowning" | "drown" => "minecraft:drown",
        "in_fire" => "minecraft:in_fire",
        "reciprocation" => "minecraft:generic",
        other => other,
    }
}

pub fn carry_out(host: &mut dyn ServerHost, level: LevelRef, acts: Vec<Act>) -> Vec<Act> {
    let mut game = Game::at(host, level);
    let dimension = level.dimension_id();
    let mut left = Vec::new();
    for act in acts {
        match act {
            Act::Set { pos, id } => {
                if game.is_loaded(pos) {
                    set_state(&mut game, pos, &id);
                }
            }
            Act::Break { pos, drops } => {
                if !game.is_loaded(pos) {
                    continue;
                }

                let stacks = if drops {
                    game.block_drops(pos)
                } else {
                    Vec::new()
                };
                if game.set_block(pos, "minecraft:air") {
                    for stack in stacks {
                        game.pop_resource(pos, stack);
                    }
                }
            }
            Act::BreakSilk { pos } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let stacks = game.block_drops_with(pos, &pickaxe(0, true));
                if game.set_block(pos, "minecraft:air") {
                    for stack in stacks {
                        game.pop_resource(pos, stack);
                    }
                }
            }
            Act::BreakSmelt { pos } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let stacks = game.block_drops(pos);
                if game.set_block(pos, "minecraft:air") {
                    for stack in stacks {
                        let stack = smelted(&game, stack);
                        game.pop_resource(pos, stack);
                    }
                }
            }
            Act::Smelt { pos } => smelt(&mut game, pos),
            Act::Harvest { pos } => {
                if game.is_loaded(pos) {
                    sigils_two::harvest_block(&mut game, pos);
                }
            }
            Act::Place {
                pos,
                block,
                from,
                slot,
            } => {
                if game.is_loaded(pos)
                    && game.is_loaded(from)
                    && game
                        .stored(from)
                        .get(slot as usize)
                        .is_some_and(Option::is_some)
                    && set_state(&mut game, pos, &block)
                {
                    take_item(&mut game, from, slot, 1);
                }
            }
            Act::Saturate { body, saturation } => {
                if let Some(player) = player_of(&*game.host, body) {
                    player.set_saturation(game.host, saturation);
                }
            }
            Act::SwapThen { a, b, then } => {
                if swap(&mut game, a, b) {
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
            Act::Swap { a, b } => {
                swap(&mut game, a, b);
            }
            Act::Hurt {
                body,
                amount,
                cause,
                by,
            } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                let by = by.and_then(|id| game.host.entity(id));

                entity.hurt(game.host, damage_id(cause), amount, by, by);
            }
            Act::Heal { body, amount } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                if let Some(living) = game.host.living(entity) {
                    living.heal(game.host, amount);
                }
            }
            Act::SetHealth { body, health } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                if let Some(living) = game.host.living(entity) {
                    living.set_health(game.host, health);
                }
            }
            Act::Effect {
                body,
                id,
                ticks,
                amplifier,
            } => {
                if let Some(entity) = game.host.entity(body) {
                    add_effect(&mut game, entity, id, ticks, amplifier);
                }
            }
            Act::ClearEffect { body, id } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                let (Some(key), Some(living)) =
                    (game.host.effect_key(id), game.host.living(entity))
                else {
                    continue;
                };
                living.remove_effect(game.host, key);
            }
            Act::Push { body, motion } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };

                entity.push(game.host, motion);
            }
            Act::Teleport { body, to } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                entity.teleport_to_level(game.host, dimension, to, None);
            }
            Act::Spawn { kind, at, effects } => {
                if let Some(body) = game.host.summon(dimension, kind, at, Compound::default()) {
                    if kind.starts_with(super::demon::PREFIX) {
                        super::demon::provoke(body);
                        super::demon_placer::forgo_crystal(game.host, body);
                    }
                    let Some(entity) = game.host.entity(body) else {
                        continue;
                    };
                    for effect in effects {
                        add_effect(&mut game, entity, effect.id, effect.ticks, effect.amplifier);
                    }
                }
            }
            Act::Thunderstorm { ticks } => {
                let _ = level.set_weather(game.host, 0, ticks, true, true);
            }
            Act::SetDayTime { time } => {
                let _ = game
                    .host
                    .commands()
                    .run_command(&format!("execute in {dimension} run time set {time}"));
            }
            Act::SpawnItem { stack, at } => drop_stack(&mut game, &stack, at),
            Act::InsertItem { pos, slot, stack } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let put = insert_item(&mut game, pos, slot, &stack);
                if put < stack.count {
                    let mut rest = stack;
                    rest.count -= put;
                    drop_stack(&mut game, &rest, centre(pos));
                }
            }
            Act::TakeItem { pos, slot, count } => {
                if game.is_loaded(pos) {
                    take_item(&mut game, pos, slot, count);
                }
            }
            Act::Route {
                from,
                from_side,
                slot,
                item,
                to,
                to_side,
                limit,
            } => route(
                &mut game,
                (from, from_side, slot),
                &item,
                (to, to_side),
                limit,
            ),
            Act::MoveOne {
                from,
                from_slot,
                to,
                to_slot,
            } => move_one(&mut game, (from, from_slot), (to, to_slot)),
            Act::Accelerate { pos, ticks } => {
                if game.is_loaded(pos) {
                    game.native_with_mod_block_entity(pos, |other| {
                        other.nbt.insert("Acceleration".into(), Tag::Int(ticks));
                    });
                }
            }
            Act::FillBiome { min, max, biome } => {
                if let Err(refusal) = game.level.fill_biome(game.host, min, max, biome) {
                    log::warn!("blood_rust: biome {biome} at {min:?} was refused: {refusal:?}");
                }
            }
            Act::SetMotion { body, motion } => set_motion(&mut game, body, motion),
            Act::SetFall { body, distance } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                entity.set_fall_distance(game.host, f64::from(distance));
            }
            Act::SetAir { body, air } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                entity.set_air_supply(game.host, air);
            }
            Act::Fly { body, allowed } => fly(&mut game, body, allowed),
            Act::Discard { body } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                entity.discard(game.host);
            }
            Act::Ignite { body, seconds } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                let ticks = i32::try_from(seconds.saturating_mul(20)).unwrap_or(i32::MAX);

                if entity.fire_ticks(game.host).is_none_or(|left| left < ticks) {
                    entity.set_remaining_fire_ticks(game.host, ticks);
                }
            }
            Act::Extinguish { body } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                entity.set_remaining_fire_ticks(game.host, 0);
            }
            Act::Fluid { pos, amount } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let mb = amount.unsigned_abs();
                if amount > 0 {
                    game.fill_fluid(pos, None::<Direction>, LIFE_ESSENCE, mb, true);
                } else if amount < 0 {
                    drain_any(&mut game, pos, mb);
                }
            }
            Act::Reagent {
                pos,
                ref id,
                amount,
            } => {
                if !reagent::change(&mut game, pos, id, amount) {
                    left.push(act);
                }
            }
            Act::Stop { .. } => left.push(act),
            Act::Omega {
                players,
                element,
                ticks,
                enchantability,
                enchantment_level,
                then,
            } => {
                if players.into_iter().any(|player| {
                    omega::convert_worn(
                        &mut game,
                        player.0,
                        element,
                        ticks,
                        enchantability,
                        enchantment_level,
                    )
                }) {
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
            Act::DemonPortal { owner, pos, then } => {
                if village::open_portal(&mut *game.host, level, pos, owner) {
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
            Act::StallOmega {
                owner,
                players,
                cost,
                ticks,
            } => {
                for player in players {
                    if network::read(|net| net.lp(owner) < cost) != Some(false) {
                        break;
                    }
                    if let Some(upkeep) = omega::stall(&mut game, player.0, ticks) {
                        let paid = (cost as f32 * upkeep.min(1.0)) as i32;
                        network::update(|net| net.syphon(owner, paid));
                    }
                }
            }
            Act::Lp { owner, delta } => {
                let amount = i32::try_from(delta.unsigned_abs()).unwrap_or(i32::MAX);
                let done = network::update(|net| {
                    if delta < 0 {
                        net.syphon(owner, amount);
                    } else {
                        net.add_from_orb(owner, amount, i32::MAX);
                    }
                });
                if done.is_none() {
                    left.push(act);
                }
            }
            Act::Explode {
                at,
                power,
                breaks,
                by,
            } => {
                let level = game.level;
                let source = by.and_then(|id| game.host.entity(id));
                let _ = level.explode(
                    game.host,
                    source,
                    at,
                    power,
                    false,
                    if breaks {
                        ExplosionInteraction::Block
                    } else {
                        ExplosionInteraction::None
                    },
                    ExplosionSettings::default(),
                );
            }
            Act::Lightning { at } => {
                let level = game.level;
                let _ = level.strike_lightning(game.host, at, false);
            }
            Act::Sound {
                name,
                at,
                volume,
                pitch,
            } => game.play_sound(name, at, volume, pitch),
            Act::Particles { name, at, motion } => particles(&mut game, name, at, motion),
            Act::Grow { pos } => {
                if game.is_loaded(pos) {
                    game.level.block_random_tick(game.host, pos);
                }
            }
            Act::Feed { body, food } => feed(&mut game, body, food),
            Act::ShortenInvulnerable { body, ticks } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };

                let Some(left) = entity
                    .damage_cooldown_time(game.host)
                    .filter(|left| *left > 0)
                else {
                    continue;
                };
                entity.set_damage_cooldown_time(game.host, (left - ticks).max(0));
            }
            Act::Launch { kind, at, motion } => {
                let Some(body) = game.host.summon(dimension, kind, at, Compound::default()) else {
                    continue;
                };
                if let Some(entity) = game.host.entity(body) {
                    entity.set_velocity(game.host, motion);
                }
            }
            Act::Fling { pos, block } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let Some(state) = game.host.block_state_id(&block) else {
                    log::debug!("blood_rust: block state {block} is not known");
                    continue;
                };

                let [x, y, z] = pos;
                let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
                if game
                    .host
                    .spawn_falling_block(dimension, state, at, [0.0; 3], Falling::default())
                {
                    game.set_block(pos, "minecraft:air");
                }
            }
            Act::Collect { item, to } => {
                let Some(entity) = game.host.entity(item) else {
                    continue;
                };
                if let Some(item_entity) = game.host.item_entity(entity) {
                    item_entity.set_pickup_delay(game.host, 0);
                }
                entity.teleport_to_level(game.host, dimension, to, None);
            }
            Act::Sacrifice {
                pos,
                amount,
                is_sacrifice,
            } => {
                if game.is_loaded(pos) {
                    altar::sacrifice_at(&mut game, pos, amount, is_sacrifice);
                }
            }
            Act::HurtThen {
                body,
                amount,
                cause,
                then,
            } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                if entity.hurt(game.host, damage_id(cause), amount, None, None) == Some(true) {
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
            Act::OwnerEffect {
                owner,
                id,
                ticks,
                amplifier,
            } => {
                if let Some(player) = game.host.player(owner.0) {
                    add_effect(&mut game, player.entity(), id, ticks, amplifier);
                }
            }
            Act::Crush {
                from,
                into,
                fortune,
                silk,
                netherrack,
                then,
            } => {
                if crush(&mut game, from, into, fortune, silk, netherrack) {
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
            Act::FillTank { pos, fluid, amount } => {
                if game.is_loaded(pos) {
                    game.fill_fluid(pos, None::<Direction>, &fluid, amount, true);
                }
            }
            Act::SetAge { body, age } => merge_int(&mut game, body, "Age", age),

            Act::Breed { body } => merge_int(&mut game, body, "InLove", 600),
            Act::ClearTarget { body } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                if let Some(mob) = game.host.mob(entity) {
                    mob.set_target(game.host, None);
                }
            }
            Act::Defuse { body } => {
                let air = game
                    .host
                    .entity(body)
                    .and_then(|entity| entity.air_supply(game.host));
                if let Some(air) = air.filter(|air| *air > 0) {
                    merge_int(&mut game, body, "Air", air - 1);
                }
            }
            Act::Freeze { pos } => {
                if game.is_loaded(pos) && game.native_block(pos) == WATER {
                    set_state(&mut game, pos, "minecraft:ice");
                }
            }
            Act::Evaporate { pos } => {
                if game.is_loaded(pos) && game.native_block(pos) == WATER {
                    game.set_block(pos, "minecraft:air");
                }
            }
            Act::SetStack { body, stack } => {
                let Some(entity) = game.host.entity(body) else {
                    continue;
                };
                let Some(item) = game.host.item_entity(entity) else {
                    continue;
                };
                match stack {
                    None => {
                        entity.discard(game.host);
                    }
                    Some(stack) => {
                        if let Some(stack) = game.engine(&bridge::engine_stack(&stack)) {
                            set_stack(&mut game, item, stack);
                        }
                    }
                }
            }
            Act::Unbind { body } => {
                let Some(item) = game
                    .host
                    .entity(body)
                    .and_then(|entity| game.host.item_entity(entity))
                else {
                    continue;
                };
                if let Some(mut stack) = item.stack(&*game.host) {
                    for entry in OWNER_ENTRIES {
                        bridge::remove_custom_data(&mut stack, entry);
                    }
                    set_stack(&mut game, item, stack);
                }
            }
            Act::Contain { pos, ticks } => {
                if game.is_loaded(pos) {
                    contain(&mut game, pos, ticks);
                }
            }
            Act::Ward { pos, veil } => ritual::ward(dimension.to_string(), pos, veil),
            Act::Meteor {
                at,
                item,
                focus,
                reagents,
                owner,
                then,
            } => {
                if meteor::launch(&mut *game.host, level, at, &focus, reagents, owner) {
                    if let Some(entity) = game.host.entity(item) {
                        entity.discard(game.host);
                    }
                    left.extend(carry_out(&mut *game.host, level, then));
                }
            }
        }
    }
    left
}

fn set_stack(game: &mut Game, item: ItemEntityRef, stack: ItemStack) {
    if let Err(error) = item.set_stack(game.host, stack) {
        log::error!("blood_rust: a dropped item kept its stack: {error:?}");
    }
}

fn contain(game: &mut Game, pos: Pos, ticks: i32) {
    if game.native_block(pos) != SPECTRAL_CONTAINER {
        let source = game
            .level
            .fluid_state(&*game.host, pos)
            .is_some_and(|f| f.is_source());
        if source {
            spectral::contain(game, pos, ticks);
            return;
        }
        if !game.set_block(pos, SPECTRAL_CONTAINER) {
            return;
        }
    }
    game.native_with_mod_block_entity(pos, |entity| {
        let key = CONTAINER_TICKS.into();
        if !matches!(entity.nbt.get(&key), Some(Tag::Int(left)) if *left >= ticks) {
            entity.nbt.insert(key, Tag::Int(ticks));
        }
    });
}

fn merge_int(game: &mut Game, body: u32, key: &str, value: i32) {
    let Some(entity) = game.host.entity(body) else {
        return;
    };
    let mut nbt = Compound::default();
    nbt.insert(key.into(), Tag::Int(value));
    entity.merge_nbt(game.host, nbt);
}

fn pickaxe(fortune: u8, silk: bool) -> Stack {
    let mut enchantments = Compound::default();
    if silk {
        enchantments.insert("minecraft:silk_touch".into(), Tag::Int(1));
    } else if fortune > 0 {
        enchantments.insert(
            "minecraft:fortune".into(),
            Tag::Int(i32::from(fortune.min(3))),
        );
    }
    let mut tool = CoreStack::new("minecraft:diamond_pickaxe", 1);
    if !enchantments.is_empty() {
        let mut components = Compound::default();
        components.insert("minecraft:enchantments".into(), Tag::Compound(enchantments));
        tool.extra = component_text::write(&components);
    }
    bridge::engine_stack(&tool)
}

fn crush(game: &mut Game, from: Pos, into: Pos, fortune: u8, silk: bool, netherrack: bool) -> bool {
    if !game.is_loaded(from) || !game.is_loaded(into) {
        return false;
    }
    let stacks = game.block_drops_with(from, &pickaxe(fortune, silk));
    if !game.set_block(from, "minecraft:air") {
        return false;
    }
    let [x, y, z] = into;
    for mut stack in stacks {
        if netherrack
            && matches!(
                stack.item.as_str(),
                "minecraft:cobblestone" | "minecraft:stone"
            )
        {
            stack.item = "minecraft:netherrack".into();
        }
        if let Some(rest) = game.native_insert_item(into, Direction::Down, stack) {
            game.pop_resource([x, y + 1, z], rest);
        }
    }
    true
}

fn state_properties(text: &str) -> BTreeMap<String, String> {
    let Some((_, rest)) = text.split_once('[') else {
        return BTreeMap::new();
    };
    rest.trim_end_matches(']')
        .split(',')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

pub(super) fn smelted(game: &Game, stack: Stack) -> Stack {
    match game.smelt(&stack) {
        Some(mut out) => {
            out.count *= stack.count;
            out
        }
        None => stack,
    }
}

fn smelt(game: &mut Game, pos: Pos) {
    if !game.is_loaded(pos) {
        return;
    }
    let Some(key) = game.key(&game.native_block(pos)) else {
        return;
    };
    let Some(input) = ItemStack::new(key, 1) else {
        return;
    };
    let input = game.stack(&input);
    let Some(out) = game.smelt(&input) else {
        return;
    };
    let Some(out) = game.engine(&out) else {
        return;
    };
    let id = game.item_id(out.item());
    set_state(game, pos, &id);
}

pub(super) fn set_state(game: &mut Game, pos: Pos, id: &str) -> bool {
    let Some(state) = game.host.block_state_id(id) else {
        log::debug!("blood_rust: block state {id} is not known");
        return false;
    };
    let level = game.level;
    place(
        &mut *game.host,
        (level, pos),
        state,
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        None,
    )
}

fn drain_any(game: &mut Game, pos: Pos, mb: u32) {
    for side in Direction::ALL {
        if game.drain_fluid(pos, side, mb, true).is_some() {
            return;
        }
    }
}

fn feed(game: &mut Game, body: u32, food: i32) {
    let Some(entity) = game.host.entity(body) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(player) = living.player(&*game.host) else {
        return;
    };
    let Some(current) = player.food(&*game.host) else {
        return;
    };
    let level = current.level.saturating_add(food).clamp(0, 20);
    player.set_food_level(game.host, level);
}

fn add_effect(game: &mut Game, entity: EntityRef, id: &str, ticks: i32, amplifier: i32) {
    let id = if id.contains(':') {
        id.to_owned()
    } else {
        effect_registry_id(id)
    };
    let Some(key) = game.host.effect_key(&id) else {
        log::debug!("blood_rust: effect {id} is not known");
        return;
    };
    if let Some(living) = game.host.living(entity) {
        let effect = ActiveEffect::new(key, ticks, amplifier, false, true, true);
        living.add_effect(game.host, &effect);
    }
}

fn player_of(host: &dyn ServerHost, body: u32) -> Option<PlayerRef> {
    let entity = host.entity(body)?;
    host.living(entity)?.player(host)
}

fn rule_effect(host: &dyn ServerHost, effect: ActiveEffect) -> Option<Active> {
    let name = READ
        .iter()
        .find(|name| host.effect_key(&effect_registry_id(name)) == Some(effect.id))?;
    Some(Active {
        id: name.to_string(),
        amplifier: effect.amplifier,
        ticks: effect.duration,
    })
}

fn effect_registry_id(name: &str) -> String {
    if VANILLA.contains(&name) {
        format!("minecraft:{name}")
    } else {
        format!("blood_rust:{name}")
    }
}

const MAX_SPEED: f64 = 10.0;

fn set_motion(game: &mut Game, body: u32, motion: [f64; 3]) {
    if motion.iter().any(|v| v.is_nan()) {
        return;
    }
    let motion = motion.map(|v| v.clamp(-MAX_SPEED, MAX_SPEED));
    let Some(entity) = game.host.entity(body) else {
        return;
    };
    match player_of(&*game.host, body) {
        Some(player) => {
            player.set_velocity(game.host, motion);
        }
        None => {
            entity.set_velocity(game.host, motion);
        }
    }
}

fn fly(game: &mut Game, body: u32, allowed: bool) {
    let Some(player) = player_of(&*game.host, body) else {
        return;
    };
    let host: &dyn ServerHost = &*game.host;
    if !allowed
        && (player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true))
    {
        return;
    }
    let Some(mut abilities) = player.abilities(host) else {
        return;
    };
    abilities.may_fly = allowed;
    if !allowed {
        abilities.flying = false;
    }
    player.set_abilities(game.host, abilities);
}

fn centre(pos: Pos) -> [f64; 3] {
    pos.map(|c| f64::from(c) + 0.5)
}

fn swap(game: &mut Game, a: Pos, b: Pos) -> bool {
    let level = game.level;
    let swapped = swap_cells(
        &mut *game.host,
        (level, a),
        (level, b),
        BlockUpdateFlags::CLIENTS,
    );
    if swapped {
        game.native_update_signal_neighbors(a);
        game.native_update_signal_neighbors(b);
    }
    swapped
}

pub(super) fn swap_cells(
    host: &mut dyn ServerHost,
    a: (LevelRef, Pos),
    b: (LevelRef, Pos),
    flags: BlockUpdateFlags,
) -> bool {
    if a.1 == b.1 && a.0.dimension() == b.0.dimension() {
        return false;
    }
    let mut name = Compound::default();
    name.insert("Name".into(), Tag::String("minecraft:air".into()));
    let Some(air) = host.block_state_from_nbt(&name) else {
        return false;
    };
    let (Some(first), Some(second)) = (read_block(host, a), read_block(host, b)) else {
        return false;
    };
    let clear = |host: &mut dyn ServerHost| {
        for (level, pos) in [a, b] {
            level.remove_block_entity(host, pos);
            let _ = level.set_block(host, pos, air, flags);
        }
    };
    clear(host);
    let swapped = place(host, b, first.0, flags, first.1.clone())
        && place(host, a, second.0, flags, second.1.clone());
    if !swapped {
        clear(host);
        let back = place(host, a, first.0, flags, first.1);
        if !(place(host, b, second.0, flags, second.1) && back) {
            log::error!(
                "blood_rust: a failed swap could not restore {:?} and {:?}",
                a.1,
                b.1
            );
        }
    }
    swapped
}

fn read_block(
    host: &dyn ServerHost,
    (level, pos): (LevelRef, Pos),
) -> Option<(BlockState, Option<Compound>)> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let state = level.block_state(host, pos)?;
    let data = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host));
    Some((state, data))
}

fn place(
    host: &mut dyn ServerHost,
    (level, pos): (LevelRef, Pos),
    state: BlockState,
    flags: BlockUpdateFlags,
    data: Option<Compound>,
) -> bool {
    match level.set_block(host, pos, state, flags) {
        Ok(true) => {}

        Ok(false) if level.block_state(host, pos) == Some(state) => {}
        other => {
            log::error!("blood_rust: could not place a block at {pos:?}: {other:?}");
            return false;
        }
    }
    let Some(data) = data else {
        return true;
    };
    host.block_entity(level, pos)
        .is_some_and(|entity| entity.replace_data(host, data).is_ok())
}

fn stored(game: &mut Game, pos: Pos, slot: u32) -> Option<Stack> {
    let held = game.stored(pos).into_iter().nth(slot as usize)??;
    Some(game.stack(&held))
}

fn insert_item(game: &mut Game, pos: Pos, slot: u32, stack: &CoreStack) -> u32 {
    let incoming = bridge::engine_stack(stack);
    let (base, room) = match stored(game, pos, slot) {
        None => (0, stack.max_stack_size),
        Some(current)
            if current.item == incoming.item
                && current.damage == incoming.damage
                && current.extra == incoming.extra =>
        {
            (
                current.count,
                stack.max_stack_size.saturating_sub(current.count),
            )
        }
        Some(_) => return 0,
    };
    let put = stack.count.min(room);
    if put == 0 {
        return 0;
    }
    let next = Stack {
        count: base + put,
        ..incoming
    };
    let Some(engine) = game.engine(&next) else {
        return 0;
    };
    if game.set_item_slot(pos, slot, Some(engine)) {
        put
    } else {
        0
    }
}

fn take_item(game: &mut Game, pos: Pos, slot: u32, count: u32) -> bool {
    let Some(current) = stored(game, pos, slot) else {
        return false;
    };
    let taken = count.min(current.count);
    if taken == 0 {
        return false;
    }
    let left = current.count - taken;
    let next = if left == 0 {
        None
    } else {
        match game.engine(&Stack {
            count: left,
            ..current
        }) {
            Some(engine) => Some(engine),
            None => return false,
        }
    };
    game.set_item_slot(pos, slot, next)
}

fn move_one(game: &mut Game, (from, from_slot): (Pos, u32), (to, to_slot): (Pos, u32)) {
    if !game.is_loaded(from) || !game.is_loaded(to) {
        return;
    }
    let Some(source) = stored(game, from, from_slot) else {
        return;
    };
    let mut one = core(game, &source);
    one.count = 1;
    let original = game.engine(&source);
    if original.is_none() || !take_item(game, from, from_slot, 1) {
        return;
    }
    if insert_item(game, to, to_slot, &one) == 0 && !game.set_item_slot(from, from_slot, original) {
        drop_stack(game, &one, centre(from));
    }
}

fn route(
    game: &mut Game,
    (from, from_side, slot): (Pos, Face, u32),
    item: &CoreStack,
    (to, to_side): (Pos, Face),
    limit: u32,
) {
    if from == to || !game.is_loaded(from) || !game.is_loaded(to) {
        return;
    }
    let level = game.level;
    let source = level.capability(game.host, &ITEMS, from, Some(game::face(from_side)));
    let target = level.capability(game.host, &ITEMS, to, Some(game::face(to_side)));
    let (Some(source), Some(target)) = (source, target) else {
        return;
    };
    let slot = slot as usize;
    if slot >= source.size(game.host) {
        return;
    }
    let held = source.amount(game.host, slot);
    let Some(resource) = source.resource(game.host, slot).filter(|_| held > 0) else {
        return;
    };

    let Some(now) = resource.to_stack(1) else {
        return;
    };
    let now = core(game, &game.stack(&now));
    if now.item_id != item.item_id || now.damage != item.damage || now.extra != item.extra {
        return;
    }
    let size = target.size(game.host);
    let mut left = held;
    if limit > 0 {
        let mut there = 0;
        for i in 0..size {
            if target.resource(game.host, i).as_ref() == Some(&resource) {
                there += target.amount(game.host, i);
            }
        }
        left = left.min(limit.saturating_sub(there));
    }
    for i in 0..size {
        if left == 0 {
            break;
        }
        let moved = game.host.transaction(|host, tx| {
            let put = target.insert(host, tx, i, &resource, left);
            if put == 0 || source.extract(host, tx, slot, &resource, put) != put {
                return Err(());
            }
            Ok(put)
        });
        left -= moved.unwrap_or(0).min(left);
    }
}

fn core(game: &Game, stack: &Stack) -> CoreStack {
    let most = game
        .key(&stack.item)
        .and_then(|key| game.host.max_stack_size(key))
        .unwrap_or(64);
    bridge::stack(stack).with_max_stack(most)
}

pub(super) fn drop_stack(game: &mut Game, stack: &CoreStack, at: [f64; 3]) {
    let dimension = game.level.dimension_id();
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String(stack.item_id.as_str().into()));
    item.insert(
        "count".into(),
        Tag::Int(i32::try_from(stack.count).unwrap_or(i32::MAX)),
    );

    let mut components = stack
        .extra
        .as_deref()
        .and_then(component_text::read)
        .unwrap_or_default();
    if stack.damage > 0 {
        components.insert("minecraft:damage".into(), Tag::Int(i32::from(stack.damage)));
    }
    if !components.is_empty() {
        item.insert("components".into(), Tag::Compound(components));
    }

    let mut nbt = Compound::default();
    nbt.insert("Item".into(), Tag::Compound(item));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    if game
        .host
        .summon(dimension, "minecraft:item", at, nbt)
        .is_none()
    {
        log::error!(
            "blood_rust: {} x{} could not be dropped",
            stack.item_id,
            stack.count
        );
    }
}

pub(super) fn particles(game: &mut Game, name: &str, at: [f64; 3], motion: [f64; 3]) {
    let swirl = name == "mobSpell";
    let name = if swirl { "entity_effect" } else { name };
    let key = PARTICLES
        .get()
        .and_then(|list| list.iter().find(|(known, _)| *known == name))
        .map(|&(_, key)| key);
    let Some(key) = key else {
        log::debug!("blood_rust: particle {name} is not registered");
        return;
    };
    let options = if swirl {
        let [r, g, b] = motion.map(|v| v as f32);
        ParticleOptions::colored(key, [r, g, b, 1.0])
    } else {
        ParticleOptions::simple(key)
    };
    game.level
        .send_particles(game.host, &options, None, at, motion, 1.0, 0);
}

pub(super) fn blood_particle(game: &mut Game, pos: Pos) {
    let Some(&(_, key)) = PARTICLES
        .get()
        .and_then(|keys| keys.iter().find(|(n, _)| *n == "entity_effect"))
    else {
        return;
    };
    let [x, y, z] = pos.map(f64::from);
    let options = ParticleOptions::colored(key, [131.0 / 255.0, 3.0 / 255.0, 3.0 / 255.0, 1.0]);
    game.level.send_particles(
        game.host,
        &options,
        None,
        [x + 0.5, y + 1.1, z + 0.5],
        [0.125, 0.0, 0.125],
        0.0,
        1,
    );
}

pub(super) fn red_dust(game: &mut Game, at: [f64; 3]) {
    let Some(&(_, key)) = PARTICLES
        .get()
        .and_then(|keys| keys.iter().find(|(n, _)| *n == "dust"))
    else {
        return;
    };
    let options = ParticleOptions::colored(key, [1.0, 0.2, 0.0, 1.0]);
    game.level
        .send_particles(game.host, &options, None, at, [0.4; 3], 0.0, 8);
}

pub(super) fn pale_dust(game: &mut Game, pos: Pos) {
    let Some(&(_, key)) = PARTICLES
        .get()
        .and_then(|keys| keys.iter().find(|(n, _)| *n == "dust"))
    else {
        return;
    };
    let [x, y, z] = pos.map(f64::from);
    let options = ParticleOptions::dust(key, [0.82, 0.941, 0.91], 1.0);
    let (at, spread) = ([x + 0.5, y + 1.1, z + 0.5], [0.125, 0.0, 0.125]);
    game.level
        .send_particles(game.host, &options, None, at, spread, 0.0, 16);
}

pub(super) fn roll(game: &mut Game, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    roll.and_then(Result::ok).map_or(0, i32::unsigned_abs)
}
