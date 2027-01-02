use super::cells::{self, POOL, RING};
use super::{DELAY_TICKS, SLOTS, Slot};
use mod_api::*;
use twilight_forust::portal::{self as rules, ARRIVAL_COOLDOWN, Cell, DIMENSION, PORTAL};

pub fn step(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != "minecraft:player" {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(who) = entity.uuid(host) else {
        return;
    };
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let Some(now) = entity.tick_count(&*host) else {
        return;
    };
    let dest = rules::destination(event.dimension == DIMENSION);
    if arriving(who, event.dimension) {
        entity.reset_fall_distance(host);
        if land(host, entity, level, event.dimension, at) {
            remember(who, Slot::Cooling(now + ARRIVAL_COOLDOWN));
        }
        return;
    }
    let in_portal = cells::name_at(&*host, level, cells::block_at(at)).as_deref() == Some(PORTAL);
    if !advance(who, in_portal, now) {
        return;
    }
    let above = [at[0], f64::from(rules::BUILD_Y_MAX + 1), at[2]];
    if entity.teleport_to_level(host, dest, above, None) {
        remember(who, Slot::Arriving(dest));
    }
}

fn remember(who: u128, slot: Slot) {
    if let Ok(mut slots) = SLOTS.lock() {
        slots.insert(who, slot);
    }
}

fn arriving(who: u128, dimension: &str) -> bool {
    SLOTS
        .lock()
        .is_ok_and(|slots| matches!(slots.get(&who), Some(Slot::Arriving(to)) if *to == dimension))
}

fn advance(who: u128, in_portal: bool, now: i32) -> bool {
    let Ok(mut slots) = SLOTS.lock() else {
        return false;
    };
    if !in_portal {
        if matches!(slots.get(&who), Some(Slot::Waiting(_))) {
            slots.remove(&who);
        }
        return false;
    }
    match slots.get(&who).copied() {
        Some(Slot::Arriving(_)) => false,
        Some(Slot::Cooling(until)) if now < until => false,
        Some(Slot::Waiting(start)) if (0..DELAY_TICKS).contains(&(now - start)) => false,
        Some(Slot::Waiting(start)) if now >= start => true,
        _ => {
            slots.insert(who, Slot::Waiting(now));
            false
        }
    }
}

fn land(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    level: LevelRef,
    dimension: &str,
    at: [f64; 3],
) -> bool {
    let [x, _, z] = cells::block_at(at);
    let r = rules::BUILD_SEARCH_RADIUS + 2;
    for cx in (x - r).div_euclid(16)..=(x + r).div_euclid(16) {
        for cz in (z - r).div_euclid(16)..=(z + r).div_euclid(16) {
            if !level.load_chunk(host, [cx, cz]) {
                return false;
            }
        }
    }
    let spot = arrive(host, level, x, z);
    entity.teleport_to_level(host, dimension, spot, None)
}

fn centre(x: i32, y: i32, z: i32) -> [f64; 3] {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

fn arrive(host: &mut dyn ServerHost, level: LevelRef, x: i32, z: i32) -> [f64; 3] {
    let r = rules::BUILD_SEARCH_RADIUS;
    let mut around: Vec<[i32; 2]> = (-r..=r)
        .flat_map(|dx| (-r..=r).map(move |dz| [x + dx, z + dz]))
        .collect();
    around.sort_by_key(|[cx, cz]| (cx - x).abs().max((cz - z).abs()));
    let portal = around.iter().find_map(|&[cx, cz]| {
        (rules::BUILD_Y_MIN..=rules::BUILD_Y_MAX)
            .find(|&cy| cells::name_at(&*host, level, [cx, cy, cz]).as_deref() == Some(PORTAL))
            .map(|cy| (cx, cy, cz))
    });
    if let Some((cx, cy, cz)) = portal {
        return centre(cx, cy, cz);
    }
    let site = around.iter().find_map(|&[ox, oz]| {
        let row = rules::build_y(ground(&*host, level, ox, oz)? + 1);
        free(&*host, level, ox, oz, row).then_some((ox, oz, row))
    });
    let (ox, oz, row) = site.unwrap_or_else(|| {
        let top = ground(&*host, level, x, z).unwrap_or(rules::BUILD_Y_MIN);
        (x, z, rules::build_y(top + 1))
    });
    build(host, level, ox, oz, row);
    centre(ox, row, oz)
}

fn ground(host: &dyn ServerHost, level: LevelRef, ox: i32, oz: i32) -> Option<i32> {
    (rules::BUILD_Y_MIN..=rules::BUILD_Y_MAX).rev().find(|&y| {
        matches!(
            cells::cell_at(host, level, [ox, y, oz]),
            Cell::Ground | Cell::Solid
        )
    })
}

fn free(host: &dyn ServerHost, level: LevelRef, ox: i32, oz: i32, row: i32) -> bool {
    POOL.iter().chain(RING.iter()).all(|[dx, dz]| {
        matches!(
            cells::cell_at(host, level, [ox + dx, row + 1, oz + dz]),
            Cell::Other | Cell::Nature
        )
    })
}

fn build(host: &mut dyn ServerHost, level: LevelRef, ox: i32, oz: i32, y: i32) {
    let layers: [(&str, i32, &[[i32; 2]]); 5] = [
        ("minecraft:stone", y - 1, &POOL),
        ("minecraft:air", y + 1, &POOL),
        ("minecraft:grass_block", y, &RING),
        ("minecraft:dandelion", y + 1, &RING),
        (PORTAL, y, &POOL),
    ];
    for (name, row, offsets) in layers {
        let Some(state) = host.block_state_id(name) else {
            continue;
        };
        for [dx, dz] in offsets {
            let _ = level.set_block(
                host,
                [ox + dx, row, oz + dz],
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
    }
}
