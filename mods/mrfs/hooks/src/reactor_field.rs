use crate::fields::{self, Laid};
use crate::network;
use crate::reactor;
use mod_api::*;
use mrfs::field::{FieldKind, SWITCH_DELAY, UPKEEP_PERIOD, create_cost, upkeep_cost};
use rekkit_hooks::{Entity, Game, machine, probe};

const TIMER: &str = "mrfs:rf_timer";
const ACTIVE: &str = "mrfs:rf_active";
const DELAY: &str = "mrfs:rf_delay";
const START_FE: u64 = 5;
const SCAN: i32 = 2;
const LAY_PER_TICK: usize = 8;
const WATER: &str = "minecraft:water";
const WATER_MB: u32 = 50;
pub const WATER_COOL: &str = "mrfs:waterCool";
const KIND: FieldKind = FieldKind::Default;
const KIND_NAME: &str = "default";
const SIDES: [(Direction, [i32; 3]); 6] = [
    (Direction::Down, [0, -1, 0]),
    (Direction::Up, [0, 1, 0]),
    (Direction::North, [0, 0, -1]),
    (Direction::South, [0, 0, 1]),
    (Direction::West, [-1, 0, 0]),
    (Direction::East, [1, 0, 0]),
];

pub fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, items: &[Option<ItemStack>]) {
    let id = reactor::id(entity);
    let timer = (machine::get::<i64>(&entity.nbt, TIMER).unwrap_or(0) + 1) % UPKEEP_PERIOD as i64;
    machine::put(&mut entity.nbt, TIMER, &timer);
    let beat = timer == 0;
    let core = chamber(game, pos);
    let planned = core.map_or_else(Vec::new, |at| shell(at, reach(pos, at)));
    let source = reactor::card(game, items);
    let wanted = source.is_some() && core.is_some_and(|at| probe::reactor(game, at).is_some());
    let stored = source
        .and_then(|link| network::power(game, pos, link))
        .map_or(0, |p| p.0);
    let active = machine::get::<bool>(&entity.nbt, ACTIVE).unwrap_or(false);
    let delay = if wanted && !active {
        (machine::get::<i64>(&entity.nbt, DELAY).unwrap_or(0) + 1).min(i64::from(SWITCH_DELAY))
    } else {
        0
    };
    let mut running =
        wanted && (active || (delay >= i64::from(SWITCH_DELAY) && stored >= START_FE));
    machine::put(&mut entity.nbt, DELAY, &if running { 0 } else { delay });
    if running {
        let mut laid = 0;
        for cell in planned.iter().copied() {
            if laid >= LAY_PER_TICK {
                break;
            }
            if fields::is_field(&game.native_block(cell)) && fields::owner(game, cell) == Some(id) {
                continue;
            }
            let Some(link) = source else {
                break;
            };
            let cost = create_cost(KIND, 1);
            if !charge(game, pos, link, cost) {
                running = false;
                break;
            }
            match fields::lay(game, id, cell, KIND_NAME, None, None, None) {
                Laid::Refused => {
                    network::give(game, pos, link, cost);
                }
                _ => laid += 1,
            }
        }
    }
    if running && beat {
        let owned = planned
            .iter()
            .filter(|cell| fields::owner(game, **cell) == Some(id))
            .count();
        running = match source {
            Some(link) => charge(game, pos, link, upkeep_cost(KIND, owned as u64)),
            None => false,
        };
    }
    machine::put(&mut entity.nbt, ACTIVE, &running);
    let water_on = water_on(&entity.nbt);
    if !running {
        let laid = if active {
            cube(pos, SCAN * 2)
                .filter(|cell| fields::owner(game, *cell) == Some(id))
                .collect()
        } else {
            planned
        };
        for cell in fields::release(game, id, &laid) {
            fields::remove(game, cell);
        }
    } else if beat && water_on {
        water(game, pos);
    }
    publish(game, pos, source, running, water_on, entity);
}

pub fn water_on(nbt: &Compound) -> bool {
    machine::get::<bool>(nbt, WATER_COOL).unwrap_or(true)
}

fn publish(
    game: &mut Game,
    pos: [i32; 3],
    source: Option<i32>,
    running: bool,
    water_on: bool,
    entity: &mut Entity,
) {
    let (stored, capacity) = source
        .and_then(|link| network::power(game, pos, link))
        .unwrap_or((0, 0));
    let state = if running {
        1
    } else if source.is_none() {
        2
    } else {
        0
    };
    entity.data = vec![
        i32::try_from(stored).unwrap_or(i32::MAX),
        i32::try_from(capacity).unwrap_or(i32::MAX),
        state,
        i32::from(water_on),
        i32::from(source.is_some()),
    ];
}

fn charge(game: &mut Game, pos: [i32; 3], link: i32, cost: u64) -> bool {
    let got = network::take(game, pos, link, cost);
    if got < cost {
        network::give(game, pos, link, got);
        false
    } else {
        true
    }
}

fn reach(pos: [i32; 3], core: [i32; 3]) -> i32 {
    if (0..3).all(|i| (pos[i] - core[i]).abs() <= 1) {
        1
    } else {
        2
    }
}

fn chamber(game: &Game, pos: [i32; 3]) -> Option<[i32; 3]> {
    (-SCAN..=SCAN)
        .flat_map(|dx| {
            (-SCAN..=SCAN).flat_map(move |dy| {
                (-SCAN..=SCAN).map(move |dz| [pos[0] + dx, pos[1] + dy, pos[2] + dz])
            })
        })
        .find(|&at| game.is_loaded(at) && game.native_block(at) == reactor::IC2_REACTOR)
}

fn water(game: &mut Game, pos: [i32; 3]) {
    let Some(core) = chamber(game, pos) else {
        return;
    };
    if !probe::reactor(game, core).is_some_and(|r| r.heat > 0) {
        return;
    }
    for (side, offset) in SIDES {
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let filled = probe::tanks(game, at)
            .iter()
            .any(|tank| tank.fluid == WATER && tank.amount >= i64::from(WATER_MB));
        if !filled {
            continue;
        }
        if let Some((_, came)) = game.drain_fluid(at, side.opposite(), WATER_MB, true) {
            probe::change_heat(game, core, -(came as i32));
            return;
        }
    }
}

fn cube(center: [i32; 3], size: i32) -> impl Iterator<Item = [i32; 3]> {
    (-size..=size).flat_map(move |dx| {
        (-size..=size).flat_map(move |dy| {
            (-size..=size).map(move |dz| [center[0] + dx, center[1] + dy, center[2] + dz])
        })
    })
}

fn shell(center: [i32; 3], size: i32) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for dx in -size..=size {
        for dy in -size..=size {
            for dz in -size..=size {
                if dx.abs().max(dy.abs()).max(dz.abs()) == size {
                    out.push([center[0] + dx, center[1] + dy, center[2] + dz]);
                }
            }
        }
    }
    out
}
