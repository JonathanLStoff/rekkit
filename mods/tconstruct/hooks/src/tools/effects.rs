use super::{tool_kind, wear};
use crate::tool_data;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as GameStack;

const FIRE_TICKS: i32 = 80;
const NAUSEA_TICKS: i32 = 100;
const HEAD_PERCENT_PER_LEVEL: u32 = 10;
const CLEAVER_LEVELS: u32 = 2;

pub fn hit(host: &mut dyn ServerHost, stack: &ItemStack, target: u32) {
    let Some(kind) = tool_kind(&*host, stack) else {
        return;
    };
    let tool = tool_data::of(stack, &kind);
    if tool.broken {
        return;
    }
    super::dig::bacon(host, stack);
    let fiery = tool.level("blaze") > 0;
    let frypan = kind == "frypan";
    let boost = match kind.as_str() {
        "battleaxe" => 1.5,
        "frypan" => 1.7,
        _ => 0.0,
    };
    let necrotic = tool.level("necrotic");
    if !fiery && !frypan && boost == 0.0 && necrotic == 0 {
        return;
    }
    let attacker = host.acting_player().map(|p| p.uuid());
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(entity) = game.host.entity(target) else {
        return;
    };
    if fiery {
        entity.set_remaining_fire_ticks(game.host, FIRE_TICKS);
    }
    if boost > 0.0
        && let Some(motion) = entity.velocity(&*game.host)
    {
        let _ = entity.set_velocity(game.host, [motion[0] * boost, motion[1], motion[2] * boost]);
    }
    let Some(living) = game.host.living(entity) else {
        return;
    };
    if frypan && let Some(key) = game.host.effect_key("minecraft:nausea") {
        let effect = ActiveEffect::new(key, NAUSEA_TICKS, 0, false, true, true);
        living.add_effect(game.host, &effect);
    }
    if necrotic > 0
        && let Some(player) = attacker
        && let Some(who) = game.level.entity_by_uuid(&*game.host, EntityUuid(player))
        && let Some(healer) = game.host.living(who)
    {
        healer.heal(game.host, necrotic as f32);
    }
}

pub fn auto_smelt(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
    let Some(held) = event.context.tool else {
        return;
    };
    let Some(kind) = tool_kind(&*host, held) else {
        return;
    };
    let tool = tool_data::of(held, &kind);
    if tool.broken || tool.level("lava") == 0 || tool.level("butter_touch") > 0 {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    for drop in event.drops.iter_mut() {
        let stack = game.stack(drop);
        let Some(mut smelted) = game.smelt(&stack) else {
            continue;
        };
        smelted.count = stack.count;
        if let Some(made) = game.engine(&smelted) {
            *drop = made;
        }
    }
}

fn head_of(kind: &str) -> Option<&'static str> {
    Some(match kind.strip_prefix("minecraft:")? {
        "skeleton" => "minecraft:skeleton_skull",
        "wither_skeleton" => "minecraft:wither_skeleton_skull",
        "zombie" => "minecraft:zombie_head",
        "creeper" => "minecraft:creeper_head",
        "player" => "minecraft:player_head",
        _ => return None,
    })
}

pub fn beheading(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(player) = event.player else {
        return;
    };
    let Some(head) = head_of(event.kind) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let game = game.with_player(player, None);
    let Some(held) = game.held().cloned() else {
        return;
    };
    let Some(held) = game.engine(&held) else {
        return;
    };
    let Some(kind) = tool_kind(&*game.host, &held) else {
        return;
    };
    let tool = tool_data::of(&held, &kind);
    if tool.broken {
        return;
    }
    let mut level = tool.level("beheading");
    if kind == "cleaver" {
        level += CLEAVER_LEVELS;
    }
    if level == 0 || wear::roll(100) >= level * HEAD_PERCENT_PER_LEVEL {
        return;
    }
    let Some(entity) = game.host.entity(event.entity) else {
        return;
    };
    let Some(at) = entity.position(&*game.host) else {
        return;
    };
    let skull = GameStack {
        item: head.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    };
    if let Some(skull) = game.engine(&skull) {
        event
            .drops
            .push(ItemDrop::new(skull, at, [0.0, 0.2, 0.0], 10));
    }
}
