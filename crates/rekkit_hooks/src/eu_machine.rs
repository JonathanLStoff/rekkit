//! What InrustrialCraft 2's machines and their add-ons do with the world the same way: the energy a
//! machine holds in its block entity, how the cables of any mod reach it, and its explosion.

use crate::eu::{EU, EuTile};
use crate::{Game, Stack, bridge, game};
use mod_api::*;
use rekkit_core::eu::blast::{Ground, blast, reach};
use rekkit_core::eu::{Buffer, Injected, electric_item};
use rekkit_core::side::Direction as Side;
use std::collections::HashMap;
use std::sync::OnceLock;

const ENERGY: &str = "energy";
const CAPACITY: &str = "eu_capacity";
const MAX_IN: &str = "eu_max_in";
const OVER: &str = "eu_over";

pub fn load(nbt: &Compound) -> Buffer {
    let int = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    Buffer {
        energy: int(ENERGY),
        capacity: int(CAPACITY),
        max_in: int(MAX_IN),
        over: int(OVER),
    }
}

pub fn store(nbt: &mut Compound, buffer: &Buffer) {
    for (key, value) in [
        (ENERGY, buffer.energy),
        (CAPACITY, buffer.capacity),
        (MAX_IN, buffer.max_in),
        (OVER, buffer.over),
    ] {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// Whether the block at a place takes energy by this side of it.
pub type Takes = fn(&Game, [i32; 3], Side) -> bool;

/// What a packet too big for the machine at a place does to it (`IC2.explodeMachineAt`).
pub type Explodes = fn(&mut Game, [i32; 3]);

/// A machine that takes energy by every side.
pub fn everywhere(_: &Game, _: [i32; 3], _: Side) -> bool {
    true
}

/// A generator: it only gives.
pub fn nowhere(_: &Game, _: [i32; 3], _: Side) -> bool {
    false
}

/// How much energy a machine asks the net for, from what it holds.
pub type Demand = fn(&Buffer) -> i32;

struct Machine {
    at: BlockSide,
    takes: Takes,
    explodes: Explodes,
    demand: Demand,
}

impl EuTile for Machine {
    fn takes(&self, host: &mut dyn ServerHost) -> bool {
        let side = self.at.side;
        let side = Side::ALL.into_iter().find(|&d| Some(game::face(d)) == side);
        let game = Game::at(host, self.at.level);
        side.is_some_and(|side| (self.takes)(&game, self.at.pos, side))
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let seen = game.native_with_mod_block_entity(self.at.pos, |entity| load(&entity.nbt));
        seen.map_or(0, |buffer| (self.demand)(&buffer))
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let mut game = Game::at(host, self.at.level);
        let done = game.native_with_mod_block_entity(self.at.pos, |entity| {
            let mut buffer = load(&entity.nbt);
            let done = buffer.inject(packet);
            store(&mut entity.nbt, &buffer);
            done
        });
        match done {
            None => packet,
            Some(Injected::Took { left }) => left,
            Some(Injected::Explodes) => {
                (self.explodes)(&mut game, self.at.pos);
                0
            }
        }
    }
}

/// Joins the blocks of `kind` to the cables of any mod. An add-on's machines pass
/// [`explode_machine`] for `explodes`.
pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, takes: Takes, explodes: Explodes) {
    joins_asking(r, kind, takes, explodes, Buffer::demand);
}

/// [`joins`] for a machine with its own rule for when it asks for energy (Advanced Rustchines ask
/// only while a whole packet still fits).
pub fn joins_asking(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    takes: Takes,
    explodes: Explodes,
    demand: Demand,
) {
    r.block_entity_capability(&EU, kind, move |_, at| {
        Some(Box::new(Machine {
            at,
            takes,
            explodes,
            demand,
        }))
    });
}

pub struct Charge {
    pub power: f32,
    /// The part of what the broken blocks would drop that is left.
    pub drops: f32,
    /// The kind of damage it does.
    pub damage: &'static str,
}

/// The blast of an overloaded machine (`IC2.explodeMachineAt`).
pub const MACHINE: Charge = Charge {
    power: 2.5,
    drops: 0.75,
    damage: "minecraft:explosion",
};

static BURST: OnceLock<ParticleKey> = OnceLock::new();

/// Once, when the mod registers: without it an explosion shows no burst.
pub fn register(r: &mut dyn Registrar) {
    BURST.get_or_init(|| r.particle_key("minecraft:explosion_emitter"));
}

/// A number under `n` from the world's own random.
pub fn roll(game: &mut Game, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    let roll = roll.and_then(Result::ok);
    roll.map_or(0, i32::unsigned_abs)
}

struct World<'a, 'b> {
    game: &'a mut Game<'b>,
    /// The resistance of the kinds of block met so far.
    known: HashMap<BlockState, Option<f32>>,
}

impl Ground for World<'_, '_> {
    fn resistance(&mut self, pos: [i32; 3]) -> Option<f32> {
        let host = &*self.game.host;
        let state = self.game.level.block_state(host, pos)?;
        *self.known.entry(state).or_insert_with(|| {
            let air = state.block().id(host).ends_with("air");
            let states = host.block_states();
            (!air).then(|| states.explosion_resistance(state)).flatten()
        })
    }

    fn height(&self) -> (i32, i32) {
        let (low, tall) = self.game.native_world_height();
        (low, low + tall)
    }

    fn random(&mut self) -> f64 {
        const STEPS: u32 = 1 << 24;
        f64::from(roll(self.game, STEPS)) / f64::from(STEPS)
    }
}

/// The machine at `pos` is gone, and what stands by it suffers (`IC2.explodeMachineAt`).
pub fn explode_machine(game: &mut Game, pos: [i32; 3]) {
    game.set_block(pos, "minecraft:air");
    explode(game, pos.map(|c| f64::from(c) + 0.5), &MACHINE);
}

/// The mod's own explosion (`ExplosionIC2`) on the world.
pub fn explode(game: &mut Game, center: [f64; 3], charge: &Charge) {
    explode_with(game, center, charge, &mut |_| {}, &mut |_, _, _| false);
}

/// [`explode`] for the mod that has more to say: `first` runs once the rays are cast and before
/// anything is hurt or broken; a block `caught` answers true for is left to it (its explosives).
pub fn explode_with(
    game: &mut Game,
    center: [f64; 3],
    charge: &Charge,
    first: &mut dyn FnMut(&mut Game),
    caught: &mut dyn FnMut(&mut Game, [i32; 3], &str) -> bool,
) {
    let far = reach(charge.power);
    let near = game
        .level
        .entities_in(game.host, center.map(|c| c - far), center.map(|c| c + far));
    let mut near = near.unwrap_or_default();
    near.retain(|&entity| {
        game.host.living(entity).is_some() || game.host.item_entity(entity).is_some()
    });
    let bodies: Vec<_> = near
        .iter()
        .map(|entity| entity.position(game.host).unwrap_or([f64::NAN; 3]))
        .collect();
    let mut world = World {
        game,
        known: HashMap::new(),
    };
    let done = blast(center, charge.power, &bodies, &mut world);
    first(game);
    game.play_sound("minecraft:entity.generic.explode", center, 4.0, 0.7);
    if let Some(&burst) = BURST.get() {
        let burst = ParticleOptions::simple(burst);
        game.level
            .send_particles(game.host, &burst, None, center, [0.0; 3], 0.0, 1);
    }
    for (entity, hit) in near.into_iter().zip(done.hits) {
        if hit.damage > 0 {
            entity.hurt(game.host, charge.damage, hit.damage as f32, None, None);
            if let Some(motion) = entity.velocity(game.host) {
                let motion = std::array::from_fn(|i| motion[i] + hit.push[i]);
                entity.set_velocity(game.host, motion);
            }
        }
    }
    let mut left: Vec<([i32; 3], Stack)> = Vec::new();
    for (pos, drops) in done.broken {
        let id = game.native_block(pos);
        if caught(game, pos, &id) {
            continue;
        }
        if drops {
            for mut stack in game.block_drops(pos) {
                let kept = |_: &u32| (roll(game, 1000) as f32) < charge.drops * 1000.0;
                stack.count = (0..stack.count).filter(kept).count() as u32;
                gather(&mut left, pos, stack);
            }
        }
        game.set_block(pos, "minecraft:air");
    }
    for (pos, stack) in left {
        game.pop_resource(pos, stack);
    }
}

/// Puts what fell near each other on one pile.
fn gather(left: &mut Vec<([i32; 3], Stack)>, pos: [i32; 3], stack: Stack) {
    if stack.count == 0 {
        return;
    }
    let cell = |pos: [i32; 3]| (pos[0].div_euclid(2), pos[2].div_euclid(2));
    let pile = left.iter_mut().rev().find(|(at, pile)| {
        let same =
            pile.item == stack.item && pile.damage == stack.damage && pile.extra == stack.extra;
        same && cell(*at) == cell(pos) && pile.count + stack.count <= 64
    });
    match pile {
        Some((_, pile)) => pile.count += stack.count,
        None => left.push((pos, stack)),
    }
}

const CHARGE: &str = "charge";

/// The EU an electric item holds (its custom data).
pub fn charge_of(item: &ItemStack) -> i32 {
    let data = bridge::custom_data(item);
    data.get(CHARGE)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

pub fn set_charge(item: &mut ItemStack, charge: i32) {
    let entry = HashMap::from([(CHARGE.to_string(), charge.to_string())]);
    bridge::set_custom_data(item, &entry, None);
}

/// The player this `game` is about, as something that wears and holds things.
pub fn player(game: &Game) -> Option<LivingRef> {
    let player = game.player()?;
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    game.host.living(entity)
}

/// `ElectricItem#use`: takes `amount` from the tool in the player's hand, which the pack on their
/// back fills first; false, with nothing taken, if that is not enough.
pub fn spend(game: &mut Game, amount: i32) -> bool {
    if game.is_creative() {
        return true;
    }
    let Some(living) = player(game) else {
        return false;
    };
    let Some(mut tool) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
        return false;
    };
    let Some(spec) = electric_item::spec(&game.item_id(tool.item())) else {
        return false;
    };
    let Some(mut charge) = fill_from_pack(game, &living, spec, charge_of(&tool)) else {
        return false;
    };
    let enough = charge >= amount;
    if enough {
        charge -= amount;
        // `ElectricItem#use` fills the tool from the pack again after the use.
        let Some(refilled) = fill_from_pack(game, &living, spec, charge) else {
            return false;
        };
        charge = refilled;
    }
    set_charge(&mut tool, charge);
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::MainHand, Some(tool)) {
        log::error!("the tool was not changed: {error:?}");
        return false;
    }
    enough
}

/// `ElectricItem#chargeFromArmor`: the pack on the chest fills a tool of its tier up to the maximum.
/// None if the pack could not be changed.
fn fill_from_pack(
    game: &mut Game,
    living: &LivingRef,
    spec: electric_item::Spec,
    charge: i32,
) -> Option<i32> {
    let Some(mut pack) = living.equipment(&*game.host, EquipmentSlot::Chest) else {
        return Some(charge);
    };
    let Some(worn) = electric_item::spec(&game.item_id(pack.item())) else {
        return Some(charge);
    };
    if !worn.provides || worn.tier < spec.tier {
        return Some(charge);
    }
    let held = charge_of(&pack);
    let gives = (spec.max_charge - charge).clamp(0, held);
    if gives == 0 {
        return Some(charge);
    }
    set_charge(&mut pack, held - gives);
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::Chest, Some(pack)) {
        log::error!("the pack was not changed: {error:?}");
        return None;
    }
    Some(charge + gives)
}

/// InrustrialCraft 2's wrenches, for the machines of an add-on that they take down too
/// (`ItemToolWrench`, `ItemToolWrenchElectric`).
pub mod wrench {
    pub const WRENCH: &str = "inrustrialcraft_2:wrench";
    pub const ELECTRIC: &str = "inrustrialcraft_2:electric_wrench";
    /// EU for one point of wear on the electric one.
    pub const EU_PER_POINT: i32 = 50;
    /// The wear of taking a machine down, and of doing so with nothing lost.
    pub const REMOVE: i32 = 10;
    pub const LOSSLESS: i32 = 200;
    /// The custom data flag of the electric wrench's lossless mode ("1" is on).
    pub const MODE: &str = "losslessMode";

    pub fn is_wrench(id: &str) -> bool {
        id == WRENCH || id == ELECTRIC
    }

    /// Wears the wrench in the player's hand by `points`; false if the electric one has not the
    /// charge.
    pub fn wear(game: &mut crate::Game, id: &str, points: i32) -> bool {
        if id == ELECTRIC {
            return super::spend(game, points * EU_PER_POINT);
        }
        game.damage_held(points);
        true
    }
}
