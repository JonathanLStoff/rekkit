use super::tool_kind;
use crate::tool_data;
use mod_api::*;
use rekkit_hooks::{Game, bridge};

const LONGSWORD: &str = "longsword";
const LONGSWORD_ID: &str = "tconstruct:longsword";
const CHARGE: &str = "tconstruct_charge";
const HOLD_TICKS: i32 = 72_000;
const LEAP_AFTER: i64 = 5;
const LIFT_STEP: f64 = 0.02;
const LIFT_BASE: f64 = 0.2;
const LIFT_CAP: f64 = 0.56;
const PUSH_STEP: f64 = 0.05;
const PUSH_CAP: f64 = 0.925;

struct Longsword;

fn usable(host: &dyn Host, stack: &ItemStack) -> bool {
    tool_kind(host, stack).as_deref() == Some(LONGSWORD) && !tool_data::of(stack, LONGSWORD).broken
}

fn charge_start(stack: &ItemStack) -> Option<i64> {
    bridge::custom_data(stack).get(CHARGE)?.parse().ok()
}

fn leap(lift: f64, push: f64, look: [f64; 3]) -> [f64; 3] {
    let flat = (look[0] * look[0] + look[2] * look[2]).sqrt();
    if flat < 1e-6 {
        return [0.0, lift, 0.0];
    }
    [look[0] / flat * push, lift, look[2] / flat * push]
}

#[mod_api::horizon_part]
impl ItemPart for Longsword {
    fn use_duration(&self, host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if usable(host, event.stack) {
            event.duration = HOLD_TICKS;
        }
    }

    fn use_animation_v2(&self, host: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        if usable(host, event.stack) {
            *event.animation = UseAnimation::Bow;
        }
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if !usable(&*host, event.stack) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut stack = event.stack.clone();
        let mut data = bridge::custom_data(&stack);
        data.insert(CHARGE.into(), game.game_time().to_string());
        bridge::set_custom_data(&mut stack, &data, None);
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let mut stack = event.stack.clone();
        let mut data = bridge::custom_data(&stack);
        if data.remove(CHARGE).is_none() {
            return;
        }
        bridge::set_custom_data(&mut stack, &data, None);
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let held = game.stack(&stack);
        game.set_held(&held);
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !event.selected || charge_start(event.stack).is_none() {
            return;
        }
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        if !usable(&*host, event.stack) {
            return;
        }
        let Some(start) = charge_start(event.stack) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let game = game.with_player(player, None);
        let ticks = game.game_time() - start;
        if ticks <= LEAP_AFTER {
            return;
        }
        let t = ticks as f64;
        let lift = (LIFT_STEP * t + LIFT_BASE).min(LIFT_CAP);
        let push = (PUSH_STEP * t).min(PUSH_CAP);
        let Some(look) = game.sight().map(|s| s[1]) else {
            return;
        };
        let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
            return;
        };
        let _ = entity.set_velocity(game.host, leap(lift, push, look));
    }
}

const RAPIER: &str = "rapier";
const RAPIER_ID: &str = "tconstruct:rapier";
const RAPIER_HOP: f64 = 0.32;
const RAPIER_PUSH: f64 = 0.5;
const UNDEAD: &[&str] = &[
    "minecraft:zombie",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:zombie_villager",
    "minecraft:zombified_piglin",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:wither_skeleton",
    "minecraft:wither",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
];
const ARTHROPOD: &[&str] = &["minecraft:spider", "minecraft:cave_spider"];

struct Rapier;

#[mod_api::horizon_part]
impl ItemPart for Rapier {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if tool_kind(&*host, event.stack).as_deref() != Some(RAPIER)
            || tool_data::of(event.stack, RAPIER).broken
        {
            return None;
        }
        let game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let look = game.sight()?[1];
        let entity = game
            .level
            .entity_by_uuid(&*game.host, EntityUuid(event.player))?;
        let _ = entity.set_velocity(game.host, leap(RAPIER_HOP, RAPIER_PUSH, look));
        Some(InteractionResult::Success)
    }
}

pub fn slain(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
    let Some(weapon) = event.weapon else {
        return;
    };
    let Ok(causing) = u32::try_from(event.source.causing) else {
        return;
    };
    let Some(entity) = host.entity(causing) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let Some(player) = living.player(&*host) else {
        return;
    };
    let uuid = player.uuid();
    let Some(kind) = tool_kind(&*host, weapon) else {
        return;
    };
    super::dig::bump_lapis(host, uuid, weapon, &kind);
}

pub fn incoming(event: &mut LivingIncomingDamageEvent<'_>) {
    let Some(weapon) = event.weapon else {
        return;
    };
    let bonus = hit_bonus(event.kind, weapon);
    if bonus > 0.0 {
        let damage = event.container.new_damage();
        event.container.set_new_damage(damage + bonus);
    }
}

fn hit_bonus(kind: &str, weapon: &ItemStack) -> f32 {
    let Some(tool) = tool_data::read(weapon) else {
        return 0.0;
    };
    if tool.broken {
        return 0.0;
    }
    let base = if UNDEAD.contains(&kind) {
        match tool.level("smite") {
            0 => return 0.0,
            level => level / 18,
        }
    } else if ARTHROPOD.contains(&kind) {
        match tool.level("anti_spider") {
            0 => return 0.0,
            level => level / 2,
        }
    } else {
        return 0.0;
    };
    (1 + base + super::wear::roll(base + 1)) as f32
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(LONGSWORD_ID);
    r.item_part(key, Longsword);
    let key = r.item_key(RAPIER_ID);
    r.item_part(key, Rapier);
}
