use crate::{Game, machine};
use mod_api::{Compound, Tag};

const REACTOR: &str = "inrustrialcraft_2:nuclear_reactor";
const ACTIVE_HEAT: i32 = 1000;
const MAX_HEAT: i64 = 10_000;
const CELL_MAX: i64 = 10_000;

pub struct Reactor {
    pub heat: i32,
    pub max_heat: i32,
    pub output: i32,
    pub running: bool,
    pub fuel_ticks: Option<i64>,
}

pub struct Energy {
    pub stored: i64,
    pub capacity: i64,
}

pub struct Tank {
    pub fluid: String,
    pub amount: i64,
    pub capacity: i64,
}

fn saved(game: &Game, pos: [i32; 3]) -> Option<Compound> {
    game.host.block_entity(game.level, pos)?.data(&*game.host)
}

fn reactor_at(game: &Game, pos: [i32; 3]) -> Option<[i32; 3]> {
    (-1..=1)
        .flat_map(|dx| {
            (-1..=1)
                .flat_map(move |dy| (-1..=1).map(move |dz| [pos[0] + dx, pos[1] + dy, pos[2] + dz]))
        })
        .find(|&at| game.is_loaded(at) && game.native_block(at) == REACTOR)
}

pub fn reactor(game: &Game, pos: [i32; 3]) -> Option<Reactor> {
    let at = reactor_at(game, pos)?;
    let nbt = saved(game, at)?;
    let state = machine::load::<serde_json::Value>(&nbt);
    let number = |key: &str, missing: i64| {
        state.as_ref().map_or(missing, |state| {
            state.get(key).and_then(|v| v.as_i64()).unwrap_or(missing)
        })
    };
    let heat = number("heat", 0) as i32;
    let max_heat = number("max_heat", MAX_HEAT) as i32;
    let output = number("output", 0) as i32;
    let fuel_ticks = game
        .item_slots(at)
        .into_iter()
        .flatten()
        .filter(|stack| game.item_id(stack.item()).ends_with("uranium_cell"))
        .map(|stack| CELL_MAX - i64::from(stack.damage()))
        .max();
    Some(Reactor {
        heat,
        max_heat,
        output,
        running: heat >= ACTIVE_HEAT || output > 0,
        fuel_ticks,
    })
}

pub fn change_heat(game: &mut Game, pos: [i32; 3], by: i32) -> i32 {
    let Some(at) = reactor_at(game, pos) else {
        return 0;
    };
    let Some(entity) = game.host.block_entity(game.level, at) else {
        return 0;
    };
    let Some(mut nbt) = entity.data(&*game.host) else {
        return 0;
    };
    let Some(mut state) = machine::load::<serde_json::Value>(&nbt) else {
        return 0;
    };
    let heat = state.get("heat").and_then(|v| v.as_i64()).unwrap_or(0);
    let max = state
        .get("max_heat")
        .and_then(|v| v.as_i64())
        .unwrap_or(MAX_HEAT);
    let next = (heat + i64::from(by)).clamp(0, max);
    if next == heat {
        return 0;
    }
    state["heat"] = serde_json::Value::from(next);
    machine::store(&mut nbt, &state);
    if entity.replace_data_quiet(game.host, nbt).is_err() {
        return 0;
    }
    game.sync(at);
    (next - heat) as i32
}

pub fn energy(game: &mut Game, pos: [i32; 3]) -> Option<Energy> {
    if !game.is_loaded(pos) {
        return None;
    }
    let storage = crate::eu::storage(game, pos)?;
    Some(Energy {
        stored: i64::from(storage.stored(game.host)),
        capacity: i64::from(storage.capacity(game.host)),
    })
}

pub fn tanks(game: &Game, pos: [i32; 3]) -> Vec<Tank> {
    if !game.is_loaded(pos) {
        return Vec::new();
    }
    let Some(nbt) = saved(game, pos) else {
        return Vec::new();
    };
    let Some(Tag::List(list)) = nbt.get(&"fluids".into()) else {
        return Vec::new();
    };
    (0..list.len())
        .map(|index| {
            let tank = machine::tank(&nbt, index, 0);
            Tank {
                fluid: tank.fluid_id().unwrap_or("").to_string(),
                amount: i64::from(tank.amount_mb()),
                capacity: 0,
            }
        })
        .collect()
}
