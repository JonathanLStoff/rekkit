use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::*;
use rekkit_hooks::Game;
use tc::golem::{Container, Core, Dropped, Golem, Jar, Job, World};
use tc::trees::Pos;

use super::{act, essentia, golem, hunt, keep, liquid};

const INTERVAL: u32 = 20;
const VERTICAL: i32 = 6;
const BUDGET: usize = 1024;
const CONTAINERS: [&str; 4] = [
    "minecraft:chest",
    "minecraft:trapped_chest",
    "minecraft:barrel",
    "minecraft:hopper",
];

type Key = (Pos, i32, u8);
type Flags = (bool, bool, bool, bool, bool);

static CLOCK: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
static SWEEPS: Mutex<Option<HashMap<u32, Sweep>>> = Mutex::new(None);

#[derive(Default)]
struct Found {
    containers: Vec<Pos>,
    crops: Vec<Pos>,
    logs: Vec<Pos>,
    fluids: Vec<Pos>,
    jars: Vec<Pos>,
}

#[derive(Default)]
struct Sweep {
    key: Key,
    cursor: usize,
    pending: Found,
    ready: Found,
}

#[derive(Default)]
struct View {
    here: Pos,
    containers: Vec<Container>,
    items: Vec<Dropped>,
    crops: Vec<Pos>,
    logs: Vec<Pos>,
    monsters: Vec<Pos>,
    animals: Vec<Pos>,
    fluids: Vec<Pos>,
    fish: Vec<Pos>,
    jars: Vec<Jar>,
}

impl World for View {
    fn here(&self) -> Pos {
        self.here
    }

    fn dropped_items(&self, _: Pos, _: i32) -> Vec<Dropped> {
        self.items.clone()
    }

    fn containers(&self, _: Pos, _: i32) -> Vec<Container> {
        self.containers.clone()
    }

    fn ripe_crops(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.crops.clone()
    }

    fn logs(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.logs.clone()
    }

    fn monsters(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.monsters.clone()
    }

    fn animals(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.animals.clone()
    }

    fn fluid_sources(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.fluids.clone()
    }

    fn fish(&self, _: Pos, _: i32) -> Vec<Pos> {
        self.fish.clone()
    }

    fn jars(&self, _: Pos, _: i32) -> Vec<Jar> {
        self.jars.clone()
    }
}

fn bounds(golem: &Golem) -> (Pos, Pos) {
    let range = golem.range();
    let lo: Pos = std::array::from_fn(|i| golem.home[i] - if i == 1 { VERTICAL } else { range });
    let hi: Pos = std::array::from_fn(|i| golem.home[i] + if i == 1 { VERTICAL } else { range });
    (lo, hi)
}

fn cell(lo: Pos, dims: [usize; 3], index: usize) -> Pos {
    let [_, dy, dz] = dims;
    [
        lo[0] + (index / (dy * dz)) as i32,
        lo[1] + ((index / dz) % dy) as i32,
        lo[2] + (index % dz) as i32,
    ]
}

fn wanted(core: Core) -> Flags {
    match core {
        Core::Fill | Core::Empty | Core::Sorting | Core::Use => (true, false, false, false, false),
        Core::Harvest => (false, true, false, false, false),
        Core::Lumber => (false, false, true, false, false),
        Core::Liquid | Core::Fish => (false, false, false, true, false),
        Core::Essentia => (false, false, false, false, true),
        _ => (false, false, false, false, false),
    }
}

fn examine(game: &mut Game<'_>, pos: Pos, flags: Flags, found: &mut Found) {
    let (containers, crops, logs, fluids, jars) = flags;
    let id = game.native_block(pos);
    if containers && (CONTAINERS.contains(&id.as_str()) || !game.item_slots(pos).is_empty()) {
        found.containers.push(pos);
    } else if crops && act::ripe(game, pos, &id) {
        found.crops.push(pos);
    } else if logs && act::is_log(game, &id) {
        found.logs.push(pos);
    } else if fluids && liquid::source(game, pos) {
        found.fluids.push(pos);
    } else if jars
        && ((id.starts_with("thaumrust_4:") && id.ends_with("jar"))
            || id == crate::essentia::ALEMBIC)
    {
        found.jars.push(pos);
    }
}

fn entities(
    game: &mut Game<'_>,
    lo: Pos,
    hi: Pos,
    items: bool,
    monsters: bool,
    animals: bool,
) -> (Vec<Dropped>, Vec<Pos>, Vec<Pos>) {
    let mut dropped = Vec::new();
    let mut mobs = Vec::new();
    let mut beasts: Vec<(String, Pos)> = Vec::new();
    let found = game
        .level
        .entities_in(
            &*game.host,
            lo.map(f64::from),
            hi.map(|v| f64::from(v) + 1.0),
        )
        .unwrap_or_default();
    for entity in found {
        let Some(at) = entity.position(&*game.host) else {
            continue;
        };
        let pos: Pos = at.map(|v| v.floor() as i32);
        if let Some(item) = game.host.item_entity(entity) {
            if let Some(stack) = item.stack(&*game.host).filter(|_| items) {
                let stack = act::to_stack(game, &stack);
                dropped.push(Dropped { pos, age: 5, stack });
            }
            continue;
        }
        if !(monsters || animals) {
            continue;
        }
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        if living.player(&*game.host).is_some() {
            continue;
        }
        let kind = entity
            .kind(&*game.host)
            .map(|k| k.id(&*game.host))
            .unwrap_or_default();
        if monsters && game.host.entity_type_in_tag(&kind, act::UNDEAD) {
            mobs.push(pos);
        } else if animals
            && hunt::ANIMALS.contains(&kind.as_str())
            && hunt::adult(&mut *game.host, entity)
        {
            beasts.push((kind, pos));
        }
    }
    let mut tally: HashMap<String, usize> = HashMap::new();
    for (kind, _) in &beasts {
        *tally.entry(kind.clone()).or_default() += 1;
    }
    let beasts = beasts
        .into_iter()
        .filter(|(kind, _)| tally[kind] > hunt::KEEP)
        .map(|(_, pos)| pos)
        .collect();
    (dropped, mobs, beasts)
}

fn take(id: u32) -> Option<Sweep> {
    SWEEPS
        .lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .remove(&id)
}

fn put(id: u32, sweep: Sweep) {
    if let Ok(mut map) = SWEEPS.lock() {
        map.get_or_insert_with(HashMap::new).insert(id, sweep);
    }
}

fn scan(host: &mut dyn ServerHost, id: u32, golem: &Golem, here: Pos) -> View {
    let mut view = View {
        here,
        ..Default::default()
    };
    let Some(core) = golem.core else {
        return view;
    };
    let Some(mut game) = Game::new(host) else {
        return view;
    };
    let (lo, hi) = bounds(golem);
    let items = matches!(core, Core::Gather);
    let monsters = matches!(core, Core::Guard);
    let animals = matches!(core, Core::Butcher);
    if items || monsters || animals {
        (view.items, view.monsters, view.animals) =
            entities(&mut game, lo, hi, items, monsters, animals);
    }
    let flags = wanted(core);
    if flags == (false, false, false, false, false) {
        return view;
    }
    let key: Key = (golem.home, golem.range(), core.meta());
    let mut sweep = take(id).filter(|s| s.key == key).unwrap_or_else(|| Sweep {
        key,
        ..Default::default()
    });
    let dims: [usize; 3] = std::array::from_fn(|i| (hi[i] - lo[i] + 1) as usize);
    let total: usize = dims.iter().product();
    let end = (sweep.cursor + BUDGET).min(total);
    for index in sweep.cursor..end {
        examine(&mut game, cell(lo, dims, index), flags, &mut sweep.pending);
    }
    if end == total {
        sweep.ready = std::mem::take(&mut sweep.pending);
        sweep.cursor = 0;
    } else {
        sweep.cursor = end;
    }
    view.crops = sweep.ready.crops.clone();
    view.logs = sweep.ready.logs.clone();
    view.fluids = sweep
        .ready
        .fluids
        .iter()
        .copied()
        .filter(|p| liquid::source(&game, *p))
        .collect();
    sweep.ready.fluids = view.fluids.clone();
    if matches!(core, Core::Fish) {
        view.fish = view
            .fluids
            .iter()
            .copied()
            .filter(|p| game.native_block([p[0], p[1] + 1, p[2]]) == "minecraft:air")
            .collect();
    }
    for pos in sweep.ready.jars.iter().copied() {
        if let Some(jar) = essentia::read(&mut game, pos) {
            view.jars.push(jar);
        }
    }
    sweep.ready.jars = view.jars.iter().map(|j| j.pos).collect();
    let mut live = Vec::new();
    for pos in sweep.ready.containers.iter().copied() {
        let slots = game.stored(pos);
        if slots.is_empty() {
            continue;
        }
        let slots = slots
            .iter()
            .map(|slot| slot.as_ref().map(|s| act::to_stack(&game, s)))
            .collect();
        view.containers.push(Container { pos, slots });
        live.push(pos);
    }
    sweep.ready.containers = live;
    put(id, sweep);
    view
}

fn chores(state: &Golem, view: &View) -> Option<Job> {
    let here = view.here();
    let near = (0..3)
        .map(|i| i64::from(here[i] - state.home[i]).pow(2))
        .sum::<i64>()
        <= 25;
    match state.core? {
        Core::Use if state.carried.is_none() => {
            let id = state.inventory.iter().flatten().next()?.id.clone();
            let chest = state.home_chest();
            let stocked = view
                .containers
                .iter()
                .any(|c| c.pos == chest && c.holds(&id));
            (near && stocked).then_some(Job::TakeFrom(chest, id))
        }
        Core::Fish if state.carried.is_some() => Some(if near {
            Job::PutInto(state.home_chest())
        } else {
            Job::GoHome
        }),
        _ => None,
    }
}

pub(super) fn tick(host: &mut dyn ServerHost, id: u32) {
    let Ok(mut clock) = CLOCK.lock() else {
        return;
    };
    let count = clock
        .get_or_insert_with(HashMap::new)
        .entry(id)
        .or_insert(id % INTERVAL);
    *count += 1;
    if *count < INTERVAL {
        return;
    }
    *count = 0;
    drop(clock);
    act(host, id);
}

fn act(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let (Some(mob), Some(position)) = (host.mob(entity), entity.position(&*host)) else {
        return;
    };
    let mut state = golem(host, id);
    let here = position.map(|v| v.floor() as i32);
    let view = scan(host, id, &state, here);
    let speed = state.speed(false);
    let job = chores(&state, &view).unwrap_or_else(|| state.next(&view));
    let walk = match job {
        Job::Idle => None,
        Job::GoHome => Some(state.home),
        Job::Walk(to) => Some(to),
        job => {
            let walk = act::run(host, &mut state, here, job);
            keep(host, id, state.clone());
            walk
        }
    };
    if let Some(to) = walk {
        mob.move_to(host, to.map(|v| f64::from(v) + 0.5), speed);
    }
}

pub(super) fn forget() {
    if let Ok(mut clock) = CLOCK.lock() {
        *clock = None;
    }
    if let Ok(mut sweeps) = SWEEPS.lock() {
        *sweeps = None;
    }
}
