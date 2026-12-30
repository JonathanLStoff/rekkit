use blood_rust::bound::WEAKNESS_AMPLIFIER;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;

const SHARD: &str = "blood_rust:weak_blood_shard";

pub(crate) fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.source.damage_type != "minecraft:player_attack" {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(key), Some(living)) = (host.effect_key("minecraft:weakness"), host.living(entity))
    else {
        return;
    };
    let weak = living
        .effects(&*host)
        .unwrap_or_default()
        .iter()
        .any(|effect| effect.id == key && effect.amplifier >= WEAKNESS_AMPLIFIER);
    if !weak {
        return;
    }
    let animal = entity
        .nbt(host)
        .is_none_or(|nbt| nbt.contains_key(&"InLove".into()));
    if animal {
        return;
    }
    let (Some(at), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let roll = level.with_random(host, |random| random.next_int_bound(2));
    if roll.and_then(Result::ok) != Some(0) {
        return;
    }
    let shard = Game::at(host, level).engine(&Stack {
        item: SHARD.into(),
        count: 1,
        damage: 0,
        extra: None,
    });
    if let Some(shard) = shard {
        event
            .drops
            .push(ItemDrop::new(shard, at, [0.0, 0.2, 0.0], 10));
    }
}
