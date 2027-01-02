use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use crate::accessories;
use crate::tool_data;
use crate::tools::wear;
use ex::armour::{
    TRAVEL_STEP, TravelPiece, VANILLA_STEP, WINGS_SNEAK_FALL, mined_speed, piece, slimy_fall,
    swim_velocity, wings_jump_velocity,
};
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use std::sync::atomic::{AtomicBool, Ordering};

const NS: &str = "tconstruct:";
const FEET: usize = 36;
const LEGS: usize = 37;
const CHEST: usize = 38;
const HEAD: usize = 39;
const WORN_SLOTS: [usize; 4] = [FEET, LEGS, CHEST, HEAD];
const GLOVE: usize = 1;
const HEART: &str = "heart_canister";
const HEART_MODIFIER: &str = "tconstruct:heart_canisters";
const TRAVEL_ARMOUR: &str = "tconstruct:travel_armour";
const BOOTS: &str = "travel_boots";
const WINGS: &str = "travel_wings";
const WINGS_FALL_CAP: f64 = 2.5;
const FEATHER_FALL: &str = "feather_fall";
const SLIMY: &str = "slimy_soles";
const MINING: &str = "mining_speed";
const RED_ITEM: &str = "tconstruct:heart_canister_red";
const YELLOW_ITEM: &str = "tconstruct:heart_canister_yellow";
const RED_TICKS: i32 = 32;
const RED_HEAL: f32 = 20.0;

static STEPPED: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
static GROUNDED: AtomicBool = AtomicBool::new(false);
static HEARTS_WRITTEN: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());
static ARMOUR_WRITTEN: Mutex<BTreeMap<u128, i32>> = Mutex::new(BTreeMap::new());
static FALLS: Mutex<BTreeMap<u128, Fall>> = Mutex::new(BTreeMap::new());
static JUMP_HELD: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
static JUMPS_USED: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());
static NIGHT_ON: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
static NIGHT_PRESSES: Mutex<Vec<u128>> = Mutex::new(Vec::new());
static NIGHT_PRESS: OnceLock<ToServer<NightPress>> = OnceLock::new();
static ZOOM_HELD: AtomicBool = AtomicBool::new(false);
static ZOOM_ON: AtomicBool = AtomicBool::new(false);
static NIGHT_HELD: AtomicBool = AtomicBool::new(false);
static LEAD_ON: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
static DODGE_LEVEL: Mutex<BTreeMap<u32, u32>> = Mutex::new(BTreeMap::new());
const LEAD_MODIFIER: &str = "lead_boots";
const LEAD_ARMOUR: &str = "tconstruct:lead_boots";
const LEAD_KNOCKBACK: f64 = 0.4;
const DODGE: &str = "perfect_dodge";
const DODGE_SIDES: u32 = 10;
const VEST: &str = "travel_chestplate";
const GOGGLES: &str = "travel_helmet";
const GOGGLES_KEY: &str = "goggles_zoom";
const NIGHT_KEY: &str = "goggles_night";
const NIGHT_EFFECT: &str = "minecraft:night_vision";
const NIGHT_MODIFIER: &str = "night_vision";
const NIGHT_TICKS: i32 = 300;
const STEALTH_EFFECT: &str = "minecraft:invisibility";
const STEALTH_MODIFIER: &str = "stealth";
const STEALTH_TICKS: i32 = 2;
const WATER_MODIFIER: &str = "water_walk";
const DOUBLE_JUMP: &str = "double_jump";
const DOUBLE_JUMP_VELOCITY: f64 = 0.42;
const MOD: &str = "tconstruct";
const GOGGLES_ZOOM: f32 = 1.7;

#[derive(PayloadCodec)]
pub struct NightPress {
    pub on: VarInt,
}

#[derive(Default, Clone, Copy)]
struct Fall {
    raw: f64,
    shown: f64,
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn game(host: &mut dyn ServerHost, uuid: u128) -> Option<Game<'_>> {
    Some(Game::new(host)?.with_player(uuid, None))
}

fn usable(stack: &Stack) -> bool {
    stack
        .item
        .strip_prefix(NS)
        .and_then(piece)
        .is_some_and(|p| stack.damage < p.durability)
}

fn trait_level(
    host: &mut dyn ServerHost,
    uuid: u128,
    slot: usize,
    id: &str,
    modifier: &str,
) -> u32 {
    let Some(mut g) = game(host, uuid) else {
        return 0;
    };
    let Some(stack) = g.slot(slot) else {
        return 0;
    };
    if stack.item.strip_prefix(NS) != Some(id) || !usable(&stack) {
        return 0;
    }
    g.engine(&stack)
        .as_ref()
        .and_then(tool_data::read)
        .map_or(0, |tool| tool.level(modifier))
}

fn eaten(id: &str) -> bool {
    matches!(id, RED_ITEM | YELLOW_ITEM)
}

fn worn(host: &mut dyn ServerHost, uuid: u128, slot: usize, id: &str) -> bool {
    game(host, uuid)
        .and_then(|mut g| g.slot(slot))
        .is_some_and(|s| s.item.strip_prefix(NS) == Some(id) && usable(&s))
}

pub fn forget(uuid: u128) {
    lock(&HEARTS_WRITTEN).remove(&uuid);
    lock(&ARMOUR_WRITTEN).remove(&uuid);
    lock(&FALLS).remove(&uuid);
    lock(&JUMP_HELD).remove(&uuid);
    lock(&JUMPS_USED).remove(&uuid);
    lock(&NIGHT_ON).remove(&uuid);
    lock(&LEAD_ON).remove(&uuid);
    lock(&NIGHT_PRESSES).retain(|&p| p != uuid);
}

fn apply_hearts(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let canisters = accessories::slot(uuid, accessories::HEARTS)
        .filter(|s| s.item.strip_prefix(NS) == Some(HEART))
        .map_or(0, |s| s.count);
    if lock(&HEARTS_WRITTEN).get(&uuid) == Some(&canisters) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Ok(id) = Identifier::parse(HEART_MODIFIER) else {
        return;
    };
    if canisters == 0 {
        living.remove_attribute_modifier(host, "minecraft:max_health", &id);
    } else {
        let amount = 2.0 * f64::from(canisters);
        let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddValue);
        living.replace_attribute_modifier(
            host,
            "minecraft:max_health",
            modifier,
            ModifierLifetime::Transient,
        );
    }
    let maximum = 20.0 + 2.0 * canisters as f32;
    if living.health(&*host).is_some_and(|health| health > maximum) {
        living.set_health(host, maximum);
    }
    lock(&HEARTS_WRITTEN).insert(uuid, canisters);
}

fn protection_now(piece: &TravelPiece, damage: u32) -> f64 {
    if damage >= piece.durability {
        return 0.0;
    }
    let base = f64::from(piece.base_defence);
    let ratio = f64::from(piece.durability - damage) / f64::from(piece.durability.max(1));
    base + (f64::from(piece.max_defence) - base) * ratio
}

fn armour_adjust(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let total: f64 = {
        let Some(mut g) = game(host, uuid) else {
            return;
        };
        WORN_SLOTS
            .into_iter()
            .filter_map(|slot| {
                let stack = g.slot(slot)?;
                let p = piece(stack.item.strip_prefix(NS)?)?;
                Some(protection_now(p, stack.damage) - f64::from(p.base_defence))
            })
            .sum()
    };
    let key = (total * 1000.0).round() as i32;
    if lock(&ARMOUR_WRITTEN).get(&uuid).copied().unwrap_or(0) == key {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Ok(id) = Identifier::parse(TRAVEL_ARMOUR) else {
        return;
    };
    if key == 0 {
        living.remove_attribute_modifier(host, "minecraft:armor", &id);
    } else {
        let modifier = AttributeModifier::new(id, total, AttributeOperation::AddValue);
        living.replace_attribute_modifier(
            host,
            "minecraft:armor",
            modifier,
            ModifierLifetime::Transient,
        );
    }
    lock(&ARMOUR_WRITTEN).insert(uuid, key);
}

fn water_walk(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    if trait_level(host, uuid, FEET, BOOTS, WATER_MODIFIER) == 0 {
        return;
    }
    let entity = player.entity();
    if entity.is_in_water(&*host) != Some(true) || game(host, uuid).is_some_and(|g| g.is_sneaking())
    {
        return;
    }
    let Some(motion) = entity.velocity(&*host) else {
        return;
    };
    if motion[1] <= 0.0 {
        entity.set_velocity(host, [motion[0], 0.0, motion[2]]);
    }
}

fn lead_boots(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let worn = trait_level(host, uuid, FEET, BOOTS, LEAD_MODIFIER) > 0;
    if worn != lock(&LEAD_ON).contains(&uuid)
        && let Some(living) = host.living(player.entity())
        && let Ok(id) = Identifier::parse(LEAD_ARMOUR)
    {
        if worn {
            let modifier = AttributeModifier::new(id, LEAD_KNOCKBACK, AttributeOperation::AddValue);
            living.replace_attribute_modifier(
                host,
                "minecraft:knockback_resistance",
                modifier,
                ModifierLifetime::Transient,
            );
            lock(&LEAD_ON).insert(uuid);
        } else {
            living.remove_attribute_modifier(host, "minecraft:knockback_resistance", &id);
            lock(&LEAD_ON).remove(&uuid);
        }
    }
    if !worn {
        return;
    }
    let entity = player.entity();
    if entity.is_in_water(&*host) != Some(true) {
        return;
    }
    let Some(motion) = entity.velocity(&*host) else {
        return;
    };
    let vy = if motion[1] > 0.0 {
        motion[1] * 0.5
    } else {
        motion[1] * 1.5
    };
    entity.set_velocity(host, [motion[0], vy, motion[2]]);
}

fn dodge_track(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let level = trait_level(host, uuid, CHEST, VEST, DODGE);
    let id = player.entity().id();
    let mut levels = lock(&DODGE_LEVEL);
    if level == 0 {
        levels.remove(&id);
    } else {
        levels.insert(id, level);
    }
}

pub fn dodge(event: &LivingIncomingDamageEvent<'_>, level: &dyn LevelRandomHost) -> Flow {
    let source = event.source;
    if source.direct == 0 || source.direct == source.causing {
        return Flow::Continue;
    }
    let Some(victim) = level.hit().and_then(|hit| hit.victim()) else {
        return Flow::Continue;
    };
    let Some(&held) = lock(&DODGE_LEVEL).get(&victim.id()) else {
        return Flow::Continue;
    };
    if wear::roll(DODGE_SIDES) < held {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn slimy(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let level = trait_level(host, uuid, FEET, BOOTS, SLIMY);
    let entity = player.entity();
    let mut falls = lock(&FALLS);
    if level == 0 {
        falls.remove(&uuid);
        return;
    }
    let Some(current) = entity.fall_distance(&*host) else {
        return;
    };
    if entity.on_ground(&*host) == Some(true) {
        falls.remove(&uuid);
        return;
    }
    let prev = falls.get(&uuid).copied().unwrap_or_default();
    let raw = if current < prev.shown {
        current
    } else {
        prev.raw + current - prev.shown
    };
    let shown = slimy_fall(raw, level);
    if shown != current {
        entity.set_fall_distance(host, shown);
    }
    falls.insert(uuid, Fall { raw, shown });
}

fn night_vision(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let pressed = {
        let mut presses = lock(&NIGHT_PRESSES);
        let before = presses.len();
        presses.retain(|&p| p != uuid);
        before != presses.len()
    };
    let was = lock(&NIGHT_ON).contains(&uuid);
    let worn = worn(host, uuid, HEAD, GOGGLES)
        && trait_level(host, uuid, HEAD, GOGGLES, NIGHT_MODIFIER) > 0;
    let now = if pressed { !was && worn } else { was && worn };
    if now {
        lock(&NIGHT_ON).insert(uuid);
    } else {
        lock(&NIGHT_ON).remove(&uuid);
    }
    if !now && !was {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(key) = host.effect_key(NIGHT_EFFECT) else {
        return;
    };
    if now {
        living.add_effect(
            host,
            &ActiveEffect::new(key, NIGHT_TICKS, 0, false, false, true),
        );
    } else {
        living.remove_effect(host, key);
    }
}

fn stealth(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    if trait_level(host, uuid, CHEST, VEST, STEALTH_MODIFIER) == 0
        || !game(host, uuid).is_some_and(|g| g.is_sneaking())
    {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(key) = host.effect_key(STEALTH_EFFECT) else {
        return;
    };
    living.add_effect(
        host,
        &ActiveEffect::new(key, STEALTH_TICKS, 0, false, false, true),
    );
}

fn double_jump(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128) {
    let entity = player.entity();
    let pressing = host
        .living(entity)
        .and_then(|living| living.is_jumping(&*host))
        .unwrap_or(false);
    let was = {
        let mut held = lock(&JUMP_HELD);
        let was = held.contains(&uuid);
        if pressing {
            held.insert(uuid);
        } else {
            held.remove(&uuid);
        }
        was
    };
    if entity.on_ground(&*host) == Some(true) {
        lock(&JUMPS_USED).remove(&uuid);
        return;
    }
    let used = lock(&JUMPS_USED).get(&uuid).copied().unwrap_or(0);
    let allowance = trait_level(host, uuid, FEET, BOOTS, DOUBLE_JUMP)
        + trait_level(host, uuid, LEGS, WINGS, DOUBLE_JUMP);
    if !pressing || was || used >= allowance {
        return;
    }
    let Some(motion) = entity.velocity(&*host) else {
        return;
    };
    if motion[1] >= 0.0 {
        return;
    }
    entity.set_velocity(host, [motion[0], DOUBLE_JUMP_VELOCITY, motion[2]]);
    entity.set_fall_distance(host, 0.0);
    lock(&JUMPS_USED).insert(uuid, used + 1);
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let entity = player.entity();
    apply_hearts(host, player, uuid);
    if trait_level(host, uuid, LEGS, WINGS, FEATHER_FALL) > 0
        && let Some(fall) = entity.fall_distance(&*host)
        && fall > WINGS_FALL_CAP
    {
        entity.set_fall_distance(host, WINGS_FALL_CAP);
    }
    if worn(host, uuid, LEGS, WINGS)
        && game(host, uuid).is_some_and(|g| g.is_sneaking())
        && let Some(motion) = entity.velocity(&*host)
        && motion[1] < WINGS_SNEAK_FALL
    {
        entity.set_velocity(host, [motion[0], WINGS_SNEAK_FALL, motion[2]]);
    }
    slimy(host, player, uuid);
    water_walk(host, player, uuid);
    lead_boots(host, player, uuid);
    dodge_track(host, player, uuid);
    double_jump(host, player, uuid);
    night_vision(host, player, uuid);
    stealth(host, player, uuid);
    armour_adjust(host, player, uuid);
    let boots = worn(host, uuid, FEET, BOOTS);
    if boots == lock(&STEPPED).contains(&uuid) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    living.set_attribute_base(
        host,
        "minecraft:step_height",
        if boots { TRAVEL_STEP } else { VANILLA_STEP },
    );
    let mut stepped = lock(&STEPPED);
    if boots {
        stepped.insert(uuid);
    } else {
        stepped.remove(&uuid);
    }
}

pub fn client(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let entity = player.entity();
    let zoom_now = host.is_down(MOD, GOGGLES_KEY);
    if zoom_now && !ZOOM_HELD.swap(true, Ordering::Relaxed) {
        ZOOM_ON.fetch_xor(true, Ordering::Relaxed);
    }
    ZOOM_HELD.store(zoom_now, Ordering::Relaxed);
    let night_now = host.is_down(MOD, NIGHT_KEY);
    if night_now
        && !NIGHT_HELD.swap(true, Ordering::Relaxed)
        && let Some(press) = NIGHT_PRESS.get()
    {
        let _ = press.send(host, &NightPress { on: VarInt(1) });
    }
    NIGHT_HELD.store(night_now, Ordering::Relaxed);
    let Some(motion) = entity.velocity(&*host) else {
        return;
    };
    let chest = host
        .local_equipment(EquipmentSlot::Chest)
        .map(|worn| worn.item().id(&*host).to_string());
    let chest = chest.as_deref().and_then(|id| id.strip_prefix(NS));
    let legs = host
        .local_equipment(EquipmentSlot::Legs)
        .map(|worn| worn.item().id(&*host).to_string());
    let legs = legs.as_deref().and_then(|id| id.strip_prefix(NS));
    let grounded = host.local_is_on_ground();
    let was_grounded = GROUNDED.swap(grounded, Ordering::Relaxed);
    let mut next = motion;
    if chest == Some(VEST) && entity.is_in_water(&*host) == Some(true) {
        next = swim_velocity(next);
    }
    if legs == Some(WINGS) && was_grounded && !grounded && motion[1] > 0.0 {
        next[1] = wings_jump_velocity(motion[1]);
    }
    if next != motion {
        host.set_local_player_velocity(next);
    }
}

pub(crate) fn break_speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let HostSide::Server(host) = host else {
        return;
    };
    let Some(player) = host.acting_player() else {
        return;
    };
    let uuid = player.uuid();
    let Some(glove) = accessories::slot(uuid, GLOVE) else {
        return;
    };
    let Some(g) = game(host, uuid) else {
        return;
    };
    let Some(tool) = g.engine(&glove).as_ref().and_then(tool_data::read) else {
        return;
    };
    let value = tool.level(MINING);
    if value > 0 {
        event.new_speed = mined_speed(event.new_speed, value as f32);
    }
}

struct HeartPart;

#[mod_api::horizon_part]
impl ItemPart for HeartPart {
    fn use_duration(&self, host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if eaten(&event.stack.item().id(host)) {
            event.duration = RED_TICKS;
        }
    }
}

pub(crate) fn finish_use(host: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    if !eaten(&event.stack.item().id(&*host)) {
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    if let Some(living) = host.living(player.entity()) {
        living.heal(host, RED_HEAL);
    }
    *event.result = event.stack.clone().shrink(1);
}

pub fn zoom(host: &dyn ClientHost) -> Option<Zoom> {
    let worn = host.local_equipment(EquipmentSlot::Head)?;
    let id = worn.item().id(host).to_string();
    (id.strip_prefix(NS) == Some(GOGGLES) && ZOOM_ON.load(Ordering::Relaxed)).then_some(Zoom {
        factor: GOGGLES_ZOOM,
        smooth: true,
        turn: 1.0,
    })
}

pub fn register(r: &mut dyn Registrar) {
    for id in [RED_ITEM, YELLOW_ITEM] {
        let key = r.item_key(id);
        r.item_part(key, HeartPart);
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let press = view.play_to_server_typed::<NightPress>(
        PayloadId("tconstruct:goggles_night".into()),
        |_, cx| {
            let player = cx.player().map_err(|error| format!("{error:?}"))?;
            lock(&NIGHT_PRESSES).push(player.uuid());
            Ok(())
        },
    );
    let _ = NIGHT_PRESS.set(press);
    r.register_key_mapping(
        KeyRegistration::new(NIGHT_KEY, "key.keyboard.g")
            .label("Toggle travel goggles night vision")
            .context(KeyConflictContext::InGame),
    );
    r.register_key_mapping(
        KeyRegistration::new(GOGGLES_KEY, "key.keyboard.z")
            .label("Zoom with travel goggles")
            .context(KeyConflictContext::InGame),
    );
}
