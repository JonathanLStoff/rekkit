use super::pech;
use super::saved;
use crate::tags;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;

const MANA_BEAN: &str = "thaumrust_4:mana_bean";
const MAX_VALUE: u32 = 32;
const GATHER_XZ: f64 = 1.5;
const GATHER_Y: f64 = 1.0;
const COMMON: &[&str] = &[
    "thaumrust_4:air_shard",
    "thaumrust_4:earth_shard",
    "thaumrust_4:fire_shard",
    "thaumrust_4:water_shard",
    "thaumrust_4:order_shard",
    "thaumrust_4:entropy_shard",
    "thaumrust_4:silver_nugget",
    "thaumrust_4:tin_nugget",
    "thaumrust_4:lead_nugget",
    "thaumrust_4:native_copper_cluster",
    MANA_BEAN,
    "thaumrust_4:glass_phial",
];
const BETTER: &[&str] = &[
    "thaumrust_4:thaumium_ingot",
    "thaumrust_4:amber",
    "thaumrust_4:quicksilver",
    "thaumrust_4:knowledge_fragment",
    "minecraft:potion",
    "minecraft:gold_ingot",
];
const RARE: &[&str] = &[
    "minecraft:golden_apple",
    "minecraft:enchanted_book",
    "thaumrust_4:primal_charm",
];
const RARE_WAND: &[&str] = &[
    "thaumrust_4:focus_pech",
    "minecraft:golden_apple",
    "minecraft:enchanted_book",
    "thaumrust_4:primal_charm",
];

fn value_of(stack: &Engine) -> Option<u32> {
    if stack.item == MANA_BEAN {
        return Some(1);
    }
    let greed = tags::of(stack).amount("greed");
    u32::try_from(greed)
        .ok()
        .filter(|value| *value > 0)
        .map(|value| value.min(MAX_VALUE))
}

pub(super) fn gather(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<u32> {
    let lo = [at[0] - GATHER_XZ, at[1] - GATHER_Y, at[2] - GATHER_XZ];
    let hi = [at[0] + GATHER_XZ, at[1] + GATHER_Y, at[2] + GATHER_XZ];
    let found = level.entities_in(&*host, lo, hi).unwrap_or_default();
    for entity in found {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(native) = item.stack(&*host) else {
            continue;
        };
        let game = Game::new(host)?;
        let stack = game.stack(&native);
        let Some(value) = value_of(&stack) else {
            continue;
        };
        let mut rest = stack;
        rest.count -= 1;
        if rest.count == 0 {
            entity.discard(game.host);
        } else if let Some(left) = game.engine(&rest) {
            let _ = item.set_stack(game.host, left);
        }
        return Some(value);
    }
    None
}

pub(super) fn interact(
    host: &mut dyn ServerHost,
    id: u32,
    kind: u8,
    player: u128,
    stack: &ItemStack,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let held = Engine {
        item: game.item_id(stack.item()),
        count: 1,
        damage: 0,
        extra: None,
    };
    let value = value_of(&held)?;
    if !saved::read(game.host, id).tame {
        return None;
    }
    let at = game.host.entity(id)?.position(&*game.host)?;
    let pos = at.map(|v| v.floor() as i32);
    let rare = if kind == pech::WAND { RARE_WAND } else { RARE };
    let roll = saved::roll(game.host, id, 20).unwrap_or(0);
    let pool = if roll < value {
        rare
    } else if roll < 5 + 2 * value {
        BETTER
    } else {
        COMMON
    };
    let pick = saved::roll(game.host, id, pool.len() as u32).unwrap_or(0) as usize;
    let native = game.engine(&Engine {
        item: pool[pick % pool.len()].into(),
        count: 1,
        damage: 0,
        extra: None,
    })?;
    let reward = game.stack(&native);
    game.pop_resource(pos, reward);
    if !game.is_creative() && !game.consume_held() {
        return None;
    }
    Some(InteractionResult::Success)
}
