use super::cells::{self, POOL};
use mod_api::*;
use twilight_forust::portal::{self as rules, IGNITER, PORTAL};

pub fn try_ignite(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != "minecraft:item" {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(&*host) else {
        return;
    };
    if stack.item().id(&*host) != IGNITER {
        return;
    }
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let pos = cells::block_at(at);
    let Some(origin) = find_origin(&*host, level, pos) else {
        return;
    };
    if !use_one(host, entity, item, stack) {
        return;
    }
    level.strike_lightning(
        host,
        [f64::from(pos[0]) + 0.5, at[1], f64::from(pos[2]) + 0.5],
        true,
    );
    fill(host, level, origin, pos[1]);
}

fn find_origin(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 2]> {
    POOL.iter()
        .map(|[dx, dz]| [pos[0] - dx, pos[2] - dz])
        .find(|[ox, oz]| {
            let (pool, under, ring, above) =
                cells::read_frame(&cells::server_reader(host, level), *ox, *oz, pos[1]);
            rules::forms(&pool, &under, &ring, &above)
        })
}

fn use_one(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    item: ItemEntityRef,
    mut stack: ItemStack,
) -> bool {
    if stack.count() <= 1 {
        return entity.discard(host);
    }
    if stack.set_count(stack.count() - 1).is_err() {
        return false;
    }
    matches!(item.set_stack(host, stack), Ok(true))
}

fn fill(host: &mut dyn ServerHost, level: LevelRef, origin: [i32; 2], y: i32) {
    let Some(state) = host.block_state_id(PORTAL) else {
        return;
    };
    for [dx, dz] in POOL {
        let at = [origin[0] + dx, y, origin[1] + dz];
        let _ = level.set_block(
            host,
            at,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}
