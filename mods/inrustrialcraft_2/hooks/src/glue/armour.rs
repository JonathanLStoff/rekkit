//! The worn armour's ticks (`#onArmorTickUpdate`) for the player. `ic2::gear::worn` decides; this reads
//! the four worn pieces once, lets each piece change its own item, and writes back only the slots that
//! changed. Hits and falls are in `shield.rs`.

use super::motion::{self, Moves};
use super::{consumables, kit};
use ic2::gear::worn::{self, Potion, Walk};
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::Mutex;

use super::utility_armour::{nightvision, solar, static_boots};

const PREFIX: &str = "inrustrialcraft_2:";
const QUANTUM_HELMET: &str = "inrustrialcraft_2:quantumsuit_helmet";
const QUANTUM_BODY: &str = "inrustrialcraft_2:quantumsuit_bodyarmor";
const SCUBA: &str = "inrustrialcraft_2:scuba_helmet";
const SOLAR: &str = "inrustrialcraft_2:solar_helmet";
const NIGHTVISION: &str = "inrustrialcraft_2:nightvision_goggles";
const STATIC_BOOTS: &str = "inrustrialcraft_2:static_boots";
const AIR_CELL: &str = "inrustrialcraft_2:compressed_air_cell";
const EMPTY_CELL: &str = "inrustrialcraft_2:empty_cell";
const TIN_CAN: &str = "inrustrialcraft_2:filled_tin_can";
const EMPTY_TIN: &str = "inrustrialcraft_2:tin_can";
/// The EU a quantum refill costs (`ItemArmorQuantumSuit`, the same as `worn`'s).
const REFILL_EU: i32 = 1_000;
/// Food a filled tin can gives (`ItemTinCan`).
const TIN_FOOD: i32 = 2;
const TIN_SATURATION: f32 = 0.95;

/// What the worn pieces keep for one player between ticks, by the player's entity id.
#[derive(Default)]
pub(super) struct Wearer {
    pub moves: Moves,
    pub walk: Walk,
    /// Where they were a tick ago: the server is not told how fast they go.
    pub last: Option<[f64; 3]>,
}

static WEARERS: Mutex<Option<HashMap<u32, Wearer>>> = Mutex::new(None);

pub(super) fn wearer<R>(key: u32, f: impl FnOnce(&mut Wearer) -> R) -> R {
    let mut all = WEARERS.lock().unwrap_or_else(|broken| broken.into_inner());
    f(all.get_or_insert_default().entry(key).or_default())
}

/// The worn item in one slot, read once; `dirty` once a piece has changed it.
pub(super) struct Piece {
    pub id: String,
    pub item: ItemStack,
    pub dirty: bool,
}

/// The player and their state this tick.
pub(super) struct Body {
    pub player: PlayerRef,
    pub entity: EntityRef,
    pub living: LivingRef,
    pub key: u32,
    pub position: [f64; 3],
    pub in_water: bool,
}

fn piece(host: &dyn Host, living: LivingRef, slot: EquipmentSlot) -> Option<Piece> {
    let item = living.equipment(host, slot)?;
    let id = item.item().id(host).to_string();
    id.starts_with(PREFIX).then_some(Piece {
        id,
        item,
        dirty: false,
    })
}

/// Writes a changed slot back; an unchanged one is not written.
fn flush(host: &mut dyn ServerHost, living: LivingRef, slot: EquipmentSlot, piece: Option<Piece>) {
    let Some(piece) = piece.filter(|piece| piece.dirty) else {
        return;
    };
    if let Err(error) = living.set_equipment(host, slot, Some(piece.item)) {
        log::error!("the armour was not changed: {error:?}");
    }
}

pub(super) fn potion_id(potion: Potion) -> &'static str {
    match potion {
        Potion::Poison => "minecraft:poison",
        Potion::Wither => "minecraft:wither",
        Potion::Radiation => "inrustrialcraft_2:radiation",
        Potion::Blindness => "minecraft:blindness",
        Potion::NightVision => "minecraft:night_vision",
        Potion::FireResistance => "minecraft:fire_resistance",
        Potion::Other => "",
    }
}

fn potion_of(host: &dyn Host, key: EffectKey) -> Potion {
    let id = key.id(host);
    match id.as_str() {
        "minecraft:poison" => Potion::Poison,
        "minecraft:wither" => Potion::Wither,
        "inrustrialcraft_2:radiation" => Potion::Radiation,
        "minecraft:blindness" => Potion::Blindness,
        "minecraft:night_vision" => Potion::NightVision,
        "minecraft:fire_resistance" => Potion::FireResistance,
        _ => Potion::Other,
    }
}

pub(super) fn add_effect(game: &mut Game, body: &Body, potion: Potion, ticks: i32, amplifier: i32) {
    let Some(key) = game.host.effect_key(potion_id(potion)) else {
        return;
    };
    let effect = ActiveEffect::new(key, ticks, amplifier, false, true, true);
    body.living.add_effect(game.host, &effect);
}

pub(super) fn remove_effect(game: &mut Game, body: &Body, potion: Potion) {
    if let Some(key) = game.host.effect_key(potion_id(potion)) {
        body.living.remove_effect(game.host, key);
    }
}

/// The first stack of `id` in the player's inventory, with its slot.
fn find_slot(game: &Game, body: &Body, id: &str) -> Option<(u32, ItemStack)> {
    let slots = body.player.inventory_slots(&*game.host)?;
    slots
        .into_iter()
        .find(|(_, item)| &*item.item().id(&*game.host) == id)
}

/// Puts `id` (one) into inventory `slot` in place of what was there.
fn swap_slot(game: &mut Game, body: &Body, slot: u32, id: &str) {
    let Some(stack) = game.engine(&kit::made(id, 1)) else {
        return;
    };
    if let Err(error) = body.player.set_inventory_slot(game.host, slot, Some(stack)) {
        log::error!("the inventory was not changed: {error:?}");
    }
}

/// The quantum helmet: breath from charge, a filled tin can for food, and the cures.
fn quantum_helmet(game: &mut Game, body: &Body, head: &mut Piece) {
    let mut charge = kit::charge_of(&head.item);
    let before = charge;
    if let Some(air) = body.entity.air_supply(&*game.host)
        && let Some(added) = worn::quantum_air(charge, air)
    {
        charge -= REFILL_EU;
        body.entity.set_air_supply(game.host, air + added);
    }
    let needs_food = body.player.needs_food(&*game.host).unwrap_or(false);
    let can = needs_food.then(|| find_slot(game, body, TIN_CAN)).flatten();
    if worn::quantum_eat(charge, needs_food, can.is_some())
        && let Some((slot, can)) = can
    {
        // As if eaten (`ItemTinCan#onEaten`): the food, what was canned; the can is used up, and an empty
        // one goes to the inventory, not into the slot.
        body.player.feed(game.host, TIN_FOOD, TIN_SATURATION);
        consumables::canned(game, body.living, consumables::can_kind(&can));
        charge -= REFILL_EU;
        let rest = kit::less(&*game, &can, 1);
        if let Err(error) = body.player.set_inventory_slot(game.host, slot, rest) {
            log::error!("the inventory was not changed: {error:?}");
        }
        if let Some(empty) = game.engine(&kit::made(EMPTY_TIN, 1))
            && let Err(error) = body.player.give_stack(game.host, empty)
        {
            log::error!("the empty tin can was not given: {error:?}");
        }
    }
    let effects = body.living.effects(&*game.host).unwrap_or_default();
    let list: Vec<(Potion, i32)> = effects
        .iter()
        .map(|effect| (potion_of(&*game.host, effect.id), effect.amplifier))
        .collect();
    let (spent, removed) = worn::cure(charge, &list);
    for index in removed {
        body.living.remove_effect(game.host, effects[index].id);
    }
    charge -= spent;
    if charge != before {
        kit::set_charge(&mut head.item, charge);
        head.dirty = true;
    }
}

/// The scuba (hazmat) helmet: fire resistance in lava, and an air cell refills breath.
fn scuba(game: &mut Game, body: &Body, complete: bool) {
    let in_lava = body.entity.is_in_lava(&*game.host).unwrap_or(false);
    let breath = body.entity.air_supply(&*game.host).unwrap_or(0);
    let cell = (breath <= 100)
        .then(|| find_slot(game, body, AIR_CELL))
        .flatten();
    let tick = worn::hazmat_helmet_tick(in_lava, breath, cell.is_some());
    if complete && body.entity.is_on_fire(&*game.host).unwrap_or(false) {
        if let Some((potion, ticks, amplifier)) = tick.effect {
            add_effect(game, body, potion, ticks, amplifier);
        }
        body.entity.clear_fire(game.host);
    }
    if tick.breath_added > 0 {
        body.entity
            .set_air_supply(game.host, breath + tick.breath_added);
    }
    if tick.use_cell
        && let Some((slot, _)) = cell
    {
        swap_slot(game, body, slot, EMPTY_CELL);
    }
}

/// Pays for what the jetpack, the leggings and the boots do on the player's client.
fn moves(
    game: &mut Game,
    body: &Body,
    chest: &mut Option<Piece>,
    legs: &mut Option<Piece>,
    feet: &mut Option<Piece>,
) {
    let last = wearer(body.key, |w| w.last.replace(body.position));
    let from = last.unwrap_or(body.position);
    let mut motion: [f64; 3] = std::array::from_fn(|axis| body.position[axis] - from[axis]);
    // The client reads its speed after gravity and drag; a hovering jetpack fires by that speed.
    if motion[1] < 0.0 {
        motion[1] = (motion[1] - 0.08) * 0.98;
    }
    let keys = motion::keys_of(body.player.uuid());
    let Some(mut input) = motion::input(&*game.host, body.living, motion, keys) else {
        return;
    };
    let costs = wearer(body.key, |w| {
        motion::step(&mut w.moves, &mut input, |slot| {
            let piece = match slot {
                EquipmentSlot::Chest => &*chest,
                EquipmentSlot::Legs => &*legs,
                _ => &*feet,
            };
            piece
                .as_ref()
                .map(|piece| (piece.id.clone(), piece.item.clone()))
        })
    });
    if let Some(text) = costs.message {
        let _ = body.player.tell(game.host, Text::literal(text.to_string()));
    }
    if costs.flew {
        body.entity.set_fall_distance(game.host, 0.0);
    }
    for (piece, cost) in [(chest, costs.chest), (legs, costs.legs), (feet, costs.feet)] {
        let Some(piece) = piece.as_mut().filter(|_| cost > 0) else {
            continue;
        };
        if piece.id == motion::JETPACK {
            piece.item.set_damage(piece.item.damage() + cost as u32);
        } else {
            let left = kit::charge_of(&piece.item) - cost;
            kit::set_charge(&mut piece.item, left.max(0));
        }
        piece.dirty = true;
    }
}

/// The worn pieces' tick for the player on the server.
pub fn tick(host: &mut dyn ServerHost, player: &PlayerRef) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let entity = player.entity();
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(position) = entity.position(&*game.host) else {
        return;
    };
    let body = Body {
        player: *player,
        entity,
        living,
        key: entity.id(),
        position,
        in_water: entity.is_in_water(&*game.host).unwrap_or(false),
    };
    let mut head = piece(&*game.host, living, EquipmentSlot::Head);
    let mut chest = piece(&*game.host, living, EquipmentSlot::Chest);
    let mut legs = piece(&*game.host, living, EquipmentSlot::Legs);
    let mut feet = piece(&*game.host, living, EquipmentSlot::Feet);

    let complete = [
        (&chest, "hazmat_suit"),
        (&legs, "hazmat_suit_leggings"),
        (&feet, "rubber_boots"),
    ]
    .iter()
    .all(|(piece, name)| {
        let id = piece
            .as_ref()
            .and_then(|piece| piece.id.strip_prefix(PREFIX));
        id == Some(name)
    });
    if let Some(piece) = head.as_mut() {
        match piece.id.as_str() {
            QUANTUM_HELMET => quantum_helmet(&mut game, &body, piece),
            SCUBA => scuba(&mut game, &body, complete),
            SOLAR => solar(&mut game, &body, &mut chest),
            NIGHTVISION => nightvision(&mut game, &body, piece),
            _ => {}
        }
    }
    if chest.as_ref().is_some_and(|piece| piece.id == QUANTUM_BODY) {
        entity.clear_fire(game.host);
    }
    if feet.as_ref().is_some_and(|piece| piece.id == STATIC_BOOTS) {
        static_boots(&game, &body, &mut chest);
    }

    moves(&mut game, &body, &mut chest, &mut legs, &mut feet);
    flush(game.host, living, EquipmentSlot::Head, head);
    flush(game.host, living, EquipmentSlot::Chest, chest);
    flush(game.host, living, EquipmentSlot::Legs, legs);
    flush(game.host, living, EquipmentSlot::Feet, feet);
}
