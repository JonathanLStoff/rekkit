use crate::plants::ID;
use mod_api::*;
use rekkit_hooks::Game;

const EVERY: i64 = 4;
const PUSH: f64 = 0.4;

pub fn listened(event: &mut EntityTickListenedEvent) {
    event.listened = true;
}

fn give(host: &mut dyn ServerHost, entity: EntityRef, id: &str, ticks: i32, amplifier: i32) {
    let Some(key) = host.effect_key(id) else {
        return;
    };
    if let Some(living) = host.living(entity) {
        let effect = ActiveEffect::new(key, ticks, amplifier, false, true, true);
        living.add_effect(host, &effect);
    }
}

pub fn ticked(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    if entity
        .tick_count(host)
        .is_none_or(|t| i64::from(t) % EVERY != 0)
    {
        return;
    }
    let (Some(level), Some(at), Some(living)) = (
        entity.level(host),
        entity.position(host),
        host.living(entity),
    ) else {
        return;
    };
    let [x, y, z] = at;
    let (px, py, pz) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let is = |host: &dyn ServerHost, pos: [i32; 3], id: &str| {
        host.block_key(id)
            .and_then(|key| host.block_state_default(key))
            .is_some_and(|own| level.block_state(host, pos) == Some(own))
    };
    let travel = is(
        &*host,
        [px, py - 1, pz],
        &format!("{ID}:paving_stone_of_travel"),
    );
    let vishroom = is(&*host, [px, py, pz], &format!("{ID}:vishroom"));
    let warding_id = format!("{ID}:paving_stone_of_warding");
    let player = living.player(&*host).is_some();
    let stone = [1, 2]
        .into_iter()
        .map(|dy| [px, py - dy, pz])
        .find(|pos| !player && is(&*host, *pos, &warding_id));
    let warding =
        stone.is_some_and(|pos| Game::at(&mut *host, level).native_neighbor_signal(pos) == 0);
    let (dx, dz) = (x - (f64::from(px) + 0.5), z - (f64::from(pz) + 0.5));
    if travel {
        give(host, entity, "minecraft:speed", 40, 1);
        give(host, entity, "minecraft:jump_boost", 40, 0);
    }
    if vishroom {
        give(host, entity, "minecraft:nausea", 200, 0);
    }
    if warding {
        let (sx, sz) = if dx.abs() + dz.abs() < 1e-6 {
            (1.0, 0.0)
        } else {
            (dx, dz)
        };
        let len = (sx * sx + sz * sz).sqrt();
        let vy = entity.velocity(&*host).map_or(0.0, |v| v[1]);
        entity.set_velocity(host, [sx / len * PUSH, vy, sz / len * PUSH]);
    }
}
