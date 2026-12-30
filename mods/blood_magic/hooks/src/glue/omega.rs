use std::collections::HashMap;

use blood_magic::alchemy::effects;
use blood_magic::omega::elements::{Attribute, Biome, Element, Piece};
use blood_magic::omega::paradigm::{
    EnchantPlan, cooldown_left, drains, element_of, enchant_plan, merged_level,
};
use blood_magic::reagent::Reagent;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};

use super::bound::{SLOTS, Worn};
use super::network;

const REAGENT_KEY: &str = "BM:OmegaReagent";
const AMOUNT_KEY: &str = "BM:OmegaAmount";

const REGEN_KEY: &str = "BM:OmegaRegen";

const COOLDOWN_KEY: &str = "BM:OmegaCooldown";

const HURT_COOLDOWN: i32 = 400;
const HURT_TIME: i32 = 10;

const ARMOUR: &str = "armour";
const ARMOUR_DAMAGE: &str = "armour_damage";

const DRAIN_PER_DAMAGE: f32 = 0.1;

const REGEN_TICKS: i32 = 50;
const HEAL_PER_TICK: f32 = 1.0;
const COST_PER_POINT: f32 = 10.0;

const MAX_ADDED_HEALTH: f32 = 20.0;

const EFFECT_TICKS: i32 = 200;
const REFRESH_BELOW: i32 = 100;
const REGENERATION: &str = "minecraft:regeneration";
const SLOWNESS: &str = "minecraft:slowness";
const FIRE_RESISTANCE: &str = "minecraft:fire_resistance";
const STRENGTH: &str = "minecraft:strength";
const MINING_FATIGUE: &str = "minecraft:mining_fatigue";
const WEAKNESS: &str = "minecraft:weakness";
const WATER_BREATHING: &str = "minecraft:water_breathing";

const SHORT_TICKS: i32 = 3;

pub fn register(_r: &mut dyn Registrar) {}

pub(super) fn piece_of(id: &str) -> Option<(Element, Piece)> {
    if !id.starts_with("blood_magic:") {
        return None;
    }
    Element::ALL
        .into_iter()
        .flat_map(|element| Piece::ALL.map(|piece| (element, piece)))
        .find(|(element, piece)| element.omega_id(*piece) == id)
}

fn stored(host: &dyn ServerHost, player: PlayerRef) -> Option<(Element, f32)> {
    let data = player.persistent_data(host)?;
    let Some(Tag::String(id)) = data.get(&REAGENT_KEY.into()) else {
        return None;
    };
    let Some(Tag::Float(bits)) = data.get(&AMOUNT_KEY.into()) else {
        return None;
    };
    let element = element_of(Reagent::from_id(&id.to_string().ok()?)?)?;
    Some((element, f32::from_bits(*bits)))
}

fn store(host: &mut dyn ServerHost, player: PlayerRef, run: Option<(Element, f32)>) -> bool {
    let Some(mut data) = player.persistent_data(&*host) else {
        return false;
    };
    if let Some((element, amount)) = run {
        let id = element.reagent().id();
        data.insert(REAGENT_KEY.into(), Tag::String(id.into()));
        data.insert(AMOUNT_KEY.into(), Tag::Float(amount.to_bits()));
    } else {
        data.remove(&REAGENT_KEY.into());
        data.remove(&AMOUNT_KEY.into());
    }
    player.set_persistent_data(host, data).is_ok()
}

const STALL_KEY: &str = "blood_magic:omega_stall";

fn stalled(host: &dyn ServerHost, player: PlayerRef) -> i32 {
    match player
        .persistent_data(host)
        .and_then(|data| data.get(&STALL_KEY.into()).cloned())
    {
        Some(Tag::Int(ticks)) => ticks,
        _ => 0,
    }
}

fn set_stalled(host: &mut dyn ServerHost, player: PlayerRef, ticks: i32) -> bool {
    let Some(mut data) = player.persistent_data(&*host) else {
        return false;
    };
    data.insert(STALL_KEY.into(), Tag::Int(ticks));
    player.set_persistent_data(host, data).is_ok()
}

pub(super) fn stall(game: &mut Game<'_>, player: u128, ticks: i32) -> Option<f32> {
    let player = game.host.player(player)?;
    let (element, _) = stored(&*game.host, player)?;
    let upkeep = element.cost_per_tick(halved(&*game.host, player.entity(), element));
    set_stalled(&mut *game.host, player, ticks).then_some(upkeep)
}

pub(super) fn forget(host: &mut dyn ServerHost, player: PlayerRef) {
    store(host, player, None);
    if let Some(living) = host.living(player.entity()) {
        clear_attributes(host, living);
    }
}

fn made_from(game: &Game<'_>, id: &str, old: &ItemStack) -> Option<ItemStack> {
    let mut stack = plain(game, id, 0, None)?;
    if let Some(binding) = network::owner_of(old) {
        network::bind(&mut stack, id, binding.owner, &binding.name, true);
    }
    let held = game.stack(old);
    let entries = HashMap::from([
        (ARMOUR.to_owned(), held.extra.unwrap_or_default()),
        (ARMOUR_DAMAGE.to_owned(), held.damage.to_string()),
    ]);
    bridge::set_custom_data(&mut stack, &entries, None);
    Some(stack)
}

fn held_in(game: &Game<'_>, id: &str, item: &ItemStack) -> Option<ItemStack> {
    let mut data = bridge::custom_data(item);
    let extra = data.remove(ARMOUR).filter(|text| !text.is_empty());
    let damage = data
        .remove(ARMOUR_DAMAGE)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    let mut stack = plain(game, id, damage, extra)?;
    if let Some(binding) = network::owner_of(item) {
        network::bind(&mut stack, id, binding.owner, &binding.name, true);
    }
    Some(stack)
}

fn plain(game: &Game<'_>, id: &str, damage: u32, extra: Option<String>) -> Option<ItemStack> {
    game.engine(&Stack {
        item: id.to_string(),
        count: 1,
        damage,
        extra,
    })
}

fn wear(game: &mut Game<'_>, living: LivingRef, slot: EquipmentSlot, item: ItemStack) -> bool {
    match living.set_equipment(game.host, slot, Some(item)) {
        Ok(changed) => changed,
        Err(error) => {
            log::error!("the armour was not changed: {error:?}");
            false
        }
    }
}

fn draw(game: &mut Game<'_>, bound: i32) -> i32 {
    let level = game.level;
    level
        .with_random(game.host, |random| random.next_int_bound(bound.max(1)))
        .and_then(Result::ok)
        .unwrap_or(0)
}

fn roll_enchants(game: &mut Game<'_>, stack: &ItemStack, plan: EnchantPlan) -> Vec<(String, i32)> {

    if plan.enchantability <= 0 {
        return Vec::new();
    }
    let item = stack.item();
    let pool: Vec<_> = game
        .host
        .enchantments()
        .into_iter()
        .filter(|e| e.max_level > 0 && game.host.enchantment_supports(&e.id, item))
        .collect();
    let mut rolled: Vec<(String, u32)> = Vec::new();
    for _ in 0..plan.rolls.max(0) {
        let picked: Vec<&str> = rolled.iter().map(|(id, _)| id.as_str()).collect();
        let fits: Vec<_> = pool
            .iter()
            .filter(|e| {
                picked
                    .iter()
                    .all(|p| *p == e.id || game.host.enchantments_compatible(p, &e.id))
            })
            .collect();
        let total: i32 = fits.iter().map(|e| e.weight as i32).sum();
        if total <= 0 {
            continue;
        }
        let mut pick = draw(game, total);
        let Some(chosen) = fits.into_iter().find(|e| {
            let weight = e.weight as i32;
            if pick < weight {
                true
            } else {
                pick -= weight;
                false
            }
        }) else {
            continue;
        };
        let cap = chosen.max_level.min(plan.level.max(1) as u32) as i32;
        let level = 1 + draw(game, cap);
        rolled.push((chosen.id.clone(), level as u32));
    }
    let mut by_id: Vec<(String, Vec<u32>)> = Vec::new();
    for (id, level) in rolled {
        match by_id.iter().position(|(p, _)| *p == id) {
            Some(i) => by_id[i].1.push(level),
            None => by_id.push((id, vec![level])),
        }
    }
    by_id
        .into_iter()
        .map(|(id, levels)| (id, merged_level(&levels) as i32))
        .collect()
}

fn set_enchantability(
    stack: &mut ItemStack,
    plan: EnchantPlan,
    enchants: &[(String, i32)],
) -> bool {
    let mut patch = Compound::default();

    if plan.enchantability > 0 {
        let mut enchantable = Compound::default();
        enchantable.insert("value".into(), Tag::Int(plan.enchantability));
        patch.insert("minecraft:enchantable".into(), Tag::Compound(enchantable));
    }
    if !enchants.is_empty() {
        let mut levels = Compound::default();
        for (id, level) in enchants {
            levels.insert(id.as_str().into(), Tag::Int(*level));
        }
        patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
    }
    stack.apply_components(&patch).is_ok()
}

pub(super) fn convert_worn(
    game: &mut Game<'_>,
    player: u128,
    element: Element,
    ticks: u32,
    enchantability: i32,
    enchantment_level: i32,
) -> bool {
    let plan = enchant_plan(enchantability, enchantment_level);
    let Some(player) = game.host.player(player) else {
        return false;
    };
    let Some(living) = game.host.living(player.entity()) else {
        return false;
    };

    let mut swaps = Vec::with_capacity(4);
    for (slot, piece) in SLOTS.into_iter().zip(Piece::ALL) {
        let Some(old) = living.equipment(&*game.host, slot) else {
            return false;
        };
        if game.item_id(old.item()) != element.bound_id(piece) {
            return false;
        }
        let Some(mut new) = made_from(game, element.omega_id(piece), &old) else {
            return false;
        };
        let enchants = roll_enchants(game, &new, plan);
        if !set_enchantability(&mut new, plan, &enchants) {
            return false;
        }
        swaps.push((slot, old, new));
    }
    if !store(&mut *game.host, player, Some((element, ticks as f32))) {
        return false;
    }
    for done in 0..swaps.len() {
        let (slot, _, new) = &swaps[done];
        if !wear(game, living, *slot, new.clone()) {
            for (slot, old, _) in &swaps[..done] {
                wear(game, living, *slot, old.clone());
            }
            forget(&mut *game.host, player);
            return false;
        }
    }
    true
}

fn biome_at(game: &Game<'_>, entity: EntityRef) -> Option<Biome> {
    let pos = entity.position(&*game.host)?.map(|c| c.floor() as i32);
    let id = game.level.biome_at(&*game.host, pos)?;
    let climate = game.level.biome_properties(&*game.host, &id)?;
    Some(Biome::of(&id, f64::from(climate.temperature)))
}

fn halved(host: &dyn ServerHost, entity: EntityRef, element: Element) -> bool {
    match element {
        Element::Fire => entity.is_on_fire(host) == Some(true),
        Element::Water => entity.is_in_water(host) == Some(true),
        Element::Earth => false,
        Element::Wind => entity.on_ground(host) == Some(false),
    }
}

fn modifier_id(attribute: Attribute, piece: Piece) -> Option<Identifier> {
    let attribute = match attribute {
        Attribute::Health => "health",
        Attribute::Damage => "damage",
        Attribute::Knockback => "knockback",
    };
    let piece = match piece {
        Piece::Helmet => "helmet",
        Piece::Plate => "plate",
        Piece::Leggings => "leggings",
        Piece::Boots => "boots",
    };
    Identifier::parse(&format!("blood_magic:omega_{attribute}_{piece}")).ok()
}

fn attribute_name(attribute: Attribute) -> &'static str {
    match attribute {
        Attribute::Health => "minecraft:max_health",
        Attribute::Damage => "minecraft:attack_damage",
        Attribute::Knockback => "minecraft:knockback_resistance",
    }
}

fn operation(attribute: Attribute) -> AttributeOperation {
    match attribute {
        Attribute::Health => AttributeOperation::AddMultipliedBase,
        Attribute::Damage => AttributeOperation::AddMultipliedTotal,
        Attribute::Knockback => AttributeOperation::AddValue,
    }
}

fn sync_attributes(
    host: &mut dyn ServerHost,
    living: LivingRef,
    worn: &Worn,
    y: i32,
    biome: Option<Biome>,
) {
    for (piece, worn) in Piece::ALL.into_iter().zip(worn) {
        let modifiers = worn
            .as_ref()
            .and_then(|(id, _)| piece_of(id))
            .map(|(element, _)| element.piece_modifiers(piece, y, biome))
            .unwrap_or_default();
        for attribute in Attribute::ALL {
            let Some(id) = modifier_id(attribute, piece) else {
                continue;
            };
            match modifiers.iter().find(|(kind, _)| *kind == attribute) {
                Some((_, amount)) => {
                    let modifier = AttributeModifier::new(id, *amount, operation(attribute));
                    living.replace_attribute_modifier(
                        host,
                        attribute_name(attribute),
                        modifier,
                        ModifierLifetime::Transient,
                    );
                }
                None => {
                    living.remove_attribute_modifier(host, attribute_name(attribute), &id);
                }
            }
        }
    }
}

const ABSORPTION: &str = "minecraft:max_absorption";

fn absorption_id() -> Option<Identifier> {
    Identifier::parse("blood_magic:omega_absorption").ok()
}

fn clear_attributes(host: &mut dyn ServerHost, living: LivingRef) {
    if let Some(id) = absorption_id() {
        living.remove_attribute_modifier(host, ABSORPTION, &id);
    }
    for piece in Piece::ALL {
        for attribute in Attribute::ALL {
            if let Some(id) = modifier_id(attribute, piece) {
                living.remove_attribute_modifier(host, attribute_name(attribute), &id);
            }
        }
    }
}

fn due(host: &mut dyn ServerHost, player: PlayerRef, rate: i32) -> bool {
    let Some(mut data) = player.persistent_data(&*host) else {
        return false;
    };
    let count = match data.get(&REGEN_KEY.into()) {
        Some(Tag::Int(count)) => *count,
        _ => 0,
    } + 1;
    let hit = count >= rate;
    data.insert(REGEN_KEY.into(), Tag::Int(if hit { 0 } else { count }));
    player.set_persistent_data(host, data).is_ok() && hit
}

fn regenerate(host: &mut dyn ServerHost, player: PlayerRef, living: LivingRef, amount: f32) -> f32 {
    let mut rate = REGEN_TICKS;
    if let Some(effect) = host
        .effect_key(REGENERATION)
        .and_then(|key| living.effect(&*host, key))
    {
        let factor = 1.5f64.powi(effect.amplifier + 1);
        rate = ((f64::from(REGEN_TICKS) / factor) as i32).max(1);
    }
    if !due(host, player, rate) {
        return 0.0;
    }
    let absorbed = living.absorption(&*host).unwrap_or(0.0);
    let added = (amount / COST_PER_POINT)
        .min(HEAL_PER_TICK)
        .min(MAX_ADDED_HEALTH - absorbed);
    if added <= 0.0 {
        return 0.0;
    }
    living.set_absorption(host, absorbed + added);
    added * COST_PER_POINT
}

fn level_of(host: &dyn ServerHost, living: LivingRef, name: &str) -> i32 {
    host.effect_key(name)
        .and_then(|key| living.effect(host, key))
        .map_or(0, |effect| effect.amplifier + 1)
}

fn cooling(host: &mut dyn ServerHost, player: PlayerRef, living: LivingRef) -> bool {
    let Some(mut data) = player.persistent_data(&*host) else {
        return false;
    };
    let mut cooldown = match data.get(&COOLDOWN_KEY.into()) {
        Some(Tag::Int(ticks)) => *ticks,
        _ => 0,
    };
    let entity = player.entity();
    let hurt = entity.hurt_time(&*host).unwrap_or(0);
    if hurt > 0 {
        cooldown = cooldown.max(HURT_COOLDOWN - HURT_TIME + hurt);
    }
    if cooldown <= 0 {
        return false;
    }
    let tick = entity
        .tick_count(&*host)
        .and_then(|t| u64::try_from(t).ok())
        .unwrap_or(0);
    let harden = level_of(
        &*host,
        living,
        &format!("blood_magic:{}", effects::SOUL_HARDEN),
    );
    let fray = level_of(
        &*host,
        living,
        &format!("blood_magic:{}", effects::SOUL_FRAY),
    );
    data.insert(
        COOLDOWN_KEY.into(),
        Tag::Int(cooldown_left(cooldown, harden, fray, tick)),
    );

    if player.set_persistent_data(host, data).is_err() {
        log::error!("the omega regeneration cooldown was not stored");
    }
    true
}

fn ensure(host: &mut dyn ServerHost, living: LivingRef, name: &str, ticks: i32, amplifier: i32) {
    let Some(key) = host.effect_key(name) else {
        return;
    };
    let running_out = match living.effect(&*host, key) {
        Some(effect) => effect.duration < REFRESH_BELOW,
        None => true,
    };
    if running_out {
        let effect = ActiveEffect::new(key, ticks, amplifier, true, true, true);
        living.add_effect(host, &effect);
    }
}

fn upkeep_effects(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    living: LivingRef,
    element: Element,
    y: i32,
) {
    let hurt = match (living.health(&*host), living.max_health(&*host)) {
        (Some(health), Some(max)) => health < max,
        _ => false,
    };
    let burning = entity.is_on_fire(&*host) == Some(true);
    let in_water = entity.is_in_water(&*host) == Some(true);
    let lava = entity.is_in_lava(&*host) == Some(true);
    match element {
        Element::Fire => {
            if burning {
                ensure(host, living, FIRE_RESISTANCE, EFFECT_TICKS, 0);
                let ticks = if lava { 2 * EFFECT_TICKS } else { EFFECT_TICKS };
                ensure(host, living, STRENGTH, ticks, i32::from(lava));
                if hurt {
                    ensure(host, living, REGENERATION, EFFECT_TICKS, i32::from(lava));
                }
            }
            if in_water {
                ensure(host, living, MINING_FATIGUE, EFFECT_TICKS, 2);
                ensure(host, living, SLOWNESS, EFFECT_TICKS, 2);
                ensure(host, living, WEAKNESS, EFFECT_TICKS, 1);
            }
        }
        Element::Water => {
            ensure(host, living, WATER_BREATHING, SHORT_TICKS, 0);
            let amphibian = format!("blood_magic:{}", effects::AMPHIBIAN);
            ensure(host, living, &amphibian, SHORT_TICKS, 0);
            if in_water && hurt {
                ensure(host, living, REGENERATION, EFFECT_TICKS, 0);
            }
        }
        Element::Earth => {
            if y < 50 && hurt {
                ensure(host, living, REGENERATION, EFFECT_TICKS, 0);
            }
            if y > 100 {
                let heavy = format!("blood_magic:{}", effects::HEAVY_HEART);
                ensure(host, living, &heavy, EFFECT_TICKS, 0);
            }
        }
        Element::Wind => {
            if y > 128 && hurt {
                ensure(host, living, REGENERATION, EFFECT_TICKS, i32::from(y > 192));
            }
            entity.reset_fall_distance(host);
        }
    }
}

pub(super) fn tick(
    game: &mut Game<'_>,
    player: PlayerRef,
    living: LivingRef,
    worn: &Worn,
    worn_off: u32,
) -> bool {
    let before = stored(&*game.host, player);
    let held = if before.is_some() {
        stalled(&*game.host, player)
    } else {
        0
    };
    if held > 0 {
        set_stalled(&mut *game.host, player, held - 1);
    }
    let y = player
        .entity()
        .position(&*game.host)
        .map_or(0, |pos| pos[1].floor() as i32);
    let biome = biome_at(game, player.entity());
    let mut left = None;
    if let Some((element, amount)) = before {
        let full = Piece::ALL.into_iter().zip(worn).all(|(piece, worn)| {
            worn.as_ref()
                .is_some_and(|(id, _)| id == element.omega_id(piece))
        });
        if full {
            let added = if cooling(&mut *game.host, player, living) {
                0.0
            } else {
                regenerate(&mut *game.host, player, living, amount)
            };
            let cost = if drains(held > 0) {
                element.cost_per_tick(halved(&*game.host, player.entity(), element))
            } else {
                0.0
            };
            let amount = amount - added - worn_off as f32 * DRAIN_PER_DAMAGE - cost;
            if amount > 0.0 {
                left = Some((element, amount));
            }
        }
    }
    if before.is_some() {
        store(&mut *game.host, player, left);
    }
    if let Some((element, _)) = left {
        sync_attributes(&mut *game.host, living, worn, y, biome);
        if let Some(id) = absorption_id() {
            let room = AttributeModifier::new(
                id,
                f64::from(MAX_ADDED_HEALTH),
                AttributeOperation::AddValue,
            );
            living.replace_attribute_modifier(
                &mut *game.host,
                ABSORPTION,
                room,
                ModifierLifetime::Transient,
            );
        }
        upkeep_effects(&mut *game.host, player.entity(), living, element, y);
        return true;
    }
    if before.is_some() {

        living.set_absorption(&mut *game.host, 0.0);
    }
    clear_attributes(&mut *game.host, living);
    for (slot, worn) in SLOTS.into_iter().zip(worn) {
        let Some((id, item)) = worn else {
            continue;
        };
        let Some((element, piece)) = piece_of(id) else {
            continue;
        };
        if let Some(bound) = held_in(game, element.bound_id(piece), item) {
            wear(game, living, slot, bound);
        }
    }
    false
}
