use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;

const RED: &str = "tconstruct:heart_canister_red";
const CHANCE: i32 = 200;
const HOSTILE: [&str; 10] = [
    "minecraft:zombie",
    "minecraft:zombie_villager",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:creeper",
    "minecraft:spider",
    "minecraft:enderman",
    "minecraft:witch",
];

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.player.is_none() || !HOSTILE.contains(&event.kind) {
        return;
    }
    if matches!(
        host.game_rule("do_mob_loot"),
        Ok(GameRuleValue::Bool(false))
    ) {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(at), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let roll = level.with_random(host, |random| random.next_int_bound(CHANCE));
    if roll.and_then(Result::ok) != Some(0) {
        return;
    }
    let canister = Game::at(host, level).engine(&Stack {
        item: RED.into(),
        count: 1,
        damage: 0,
        extra: None,
    });
    if let Some(canister) = canister {
        event
            .drops
            .push(ItemDrop::new(canister, at, [0.0, 0.2, 0.0], 10));
    }
}
