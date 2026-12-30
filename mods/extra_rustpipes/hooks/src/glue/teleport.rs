use super::pipes::{is_pipe_of, next};
use super::{dice, draw, int, on};
use ap::network::{self, Station};
use ap::{Direction, Family, Kind};
use mod_api::{Capability, Compound, DimensionKey, LevelRef, Tag};
use rekkit_hooks::power::MjConduit;
use rekkit_hooks::{Game, Stack, conduit, game, power};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const FREQUENCY: &str = "freq";
pub const RECEIVES: &str = "can_receive";
pub const OWNER: &str = "owner";

type Stations = HashMap<(DimensionKey, [i32; 3]), Station>;
static STATIONS: LazyLock<Mutex<Stations>> = LazyLock::new(Mutex::default);

thread_local! {

    static PASSING: RefCell<Vec<[i32; 3]>> = const { RefCell::new(Vec::new()) };
}

pub fn owner(nbt: &Compound) -> String {
    match nbt.get(&OWNER.into()) {
        Some(Tag::String(name)) => name.to_string_lossy(),
        _ => String::new(),
    }
}

pub fn read(kind: Kind, nbt: &Compound) -> Station {
    Station {
        kind,
        frequency: int(nbt, FREQUENCY),
        owner: network::owner(&owner(nbt)),
        receives: on(nbt, RECEIVES),
    }
}

pub fn here(level: LevelRef, pos: [i32; 3], station: Station) {
    if let Ok(mut all) = STATIONS.lock() {
        all.insert((level.dimension(), pos), station);
    }
}

pub fn stopped() {
    if let Ok(mut all) = STATIONS.lock() {
        all.clear();
    }
}

pub fn connected(game: &mut Game, pos: [i32; 3], any: bool) -> Vec<[i32; 3]> {
    let here = game.level.dimension();

    let alone = game.host.server_max_players().is_none();
    let Ok(mut all) = STATIONS.lock() else {
        return Vec::new();
    };
    all.retain(|&(dimension, at), station| {
        dimension != here
            || game.is_loaded(at) && Kind::from_id(&game.native_block(at)) == Some(station.kind)
    });
    let Some(me) = all.get(&(here, pos)) else {
        return Vec::new();
    };
    let reached = all.iter().filter(|((dimension, at), station)| {
        *dimension == here && *at != pos && me.reaches(station, alone, any)
    });
    let mut reached: Vec<_> = reached.map(|((_, at), _)| *at).collect();
    reached.sort_unstable();
    reached
}

pub fn send(game: &mut Game, pos: [i32; 3], stack: &Stack) -> bool {
    let mut dice = dice(game.game_time(), pos);
    let mut stations = connected(game, pos, false);
    let Some(to) = draw(&mut stations, &mut dice) else {
        return false;
    };
    let mut sides = Vec::from(Direction::ALL);
    sides.retain(|&side| next(to, side) != pos && conduit::item_joins(game, to, side));
    let side = draw(&mut sides, &mut dice);
    side.is_some_and(|side| conduit::item_pass(game, to, side, stack))
}

pub fn pour(game: &mut Game, pos: [i32; 3], fluid: &str, mb: u32) -> u32 {
    if !enter(pos) {
        return 0;
    }
    let mut dice = dice(game.game_time(), pos);
    let mut stations = connected(game, pos, false);
    let mut taken = 0;
    if let Some(to) = draw(&mut stations, &mut dice) {
        let mut sides = Vec::from(Direction::ALL);
        sides.retain(|&side| is_pipe_of(game, next(to, side), Family::Liquids));
        while let (0, Some(side)) = (taken, draw(&mut sides, &mut dice)) {
            taken = game.fill_fluid(next(to, side), game::face(side.opposite()), fluid, mb, true);
        }
    }
    PASSING.with_borrow_mut(|passing| passing.pop());
    taken
}

fn enter(pos: [i32; 3]) -> bool {
    PASSING.with_borrow_mut(|passing| {
        let free = !passing.contains(&pos);
        if free {
            passing.push(pos);
        }
        free
    })
}

fn power_pipes(game: &mut Game, pos: [i32; 3]) -> Vec<Capability<dyn MjConduit>> {
    let sides = Direction::ALL.into_iter();
    sides
        .filter_map(|side| power::conduit(game, pos, side))
        .collect()
}

pub fn feed(game: &mut Game, pos: [i32; 3], mj: f64) {
    let asking: Vec<_> = connected(game, pos, false)
        .into_iter()
        .map(|to| {
            let mut pipes = power_pipes(game, to);
            pipes.retain(|pipe| pipe.asked(game.host) > 0.0);
            pipes
        })
        .collect();
    let counts: Vec<_> = asking.iter().map(Vec::len).collect();
    for (pipes, mj) in asking.iter().zip(network::share(mj, &counts)) {
        for pipe in pipes {
            pipe.receive(game.host, mj);
        }
    }
}

pub fn ask(game: &mut Game, pos: [i32; 3], mj: i32) {
    let here = (game.level.dimension(), pos);
    let receives = STATIONS
        .lock()
        .is_ok_and(|all| all.get(&here).is_some_and(|me| me.receives));
    if !receives || !enter(pos) {
        return;
    }
    for to in connected(game, pos, true) {
        for pipe in power_pipes(game, to) {
            pipe.request(game.host, mj);
        }
    }
    PASSING.with_borrow_mut(|passing| passing.pop());
}
