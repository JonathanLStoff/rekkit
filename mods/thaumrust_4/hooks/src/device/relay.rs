use super::transducer::{Charge, ENERGIZED, PRIMALS, pack, unpack};
use crate::essentia::cancel;
use crate::worktable;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tc::aspect::AspectList;
use tc::vis::Network;

const VIS_RELAY: &str = "thaumrust_4:vis_relay";
const CHARGE_RELAY: &str = "thaumrust_4:vis_charge_relay";
const WAND: &str = "thaumrust_4:wand";
const CHARGE_KEY: &str = "Charge";
const KEY: &str = "Relay";
const EVERY: i64 = 40;

static TRACKED: Mutex<Vec<(String, [i32; 3], bool)>> = Mutex::new(Vec::new());

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct RelayState {
    colour: Option<u8>,
}

pub fn track(dimension: &str, pos: [i32; 3], source: bool) {
    let mut list = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
    let entry = (dimension.to_owned(), pos, source);
    if !list.contains(&entry) {
        list.push(entry);
    }
}

pub fn forget() {
    TRACKED.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn alive(game: &mut Game<'_>, pos: [i32; 3], source: bool) -> bool {
    let block = game.native_block(pos);
    if source {
        block == ENERGIZED
    } else {
        block == VIS_RELAY || block == CHARGE_RELAY
    }
}

fn open(id: &str) -> bool {
    let path = id.rsplit(':').next().unwrap_or(id);
    matches!(
        path,
        "air"
            | "cave_air"
            | "void_air"
            | "water"
            | "lava"
            | "fire"
            | "grass"
            | "short_grass"
            | "tall_grass"
            | "fern"
            | "large_fern"
            | "seagrass"
            | "tall_seagrass"
            | "vine"
            | "glass"
            | "glass_pane"
            | "torch"
            | "wall_torch"
            | "soul_torch"
            | "soul_wall_torch"
            | "redstone_torch"
            | "redstone_wall_torch"
    ) || path.ends_with("_glass")
        || path.ends_with("_glass_pane")
        || path.ends_with("_sapling")
        || path.ends_with("_flower")
}

fn clear(game: &Game<'_>, a: [i32; 3], b: [i32; 3]) -> bool {
    let steps = (0..3).map(|k| (b[k] - a[k]).abs()).max().unwrap_or(0);
    (1..steps).all(|s| {
        let f = f64::from(s) / f64::from(steps);
        let at: [i32; 3] =
            std::array::from_fn(|k| (f64::from(a[k]) + f64::from(b[k] - a[k]) * f).round() as i32);
        game.is_loaded(at) && open(&game.native_block(at))
    })
}

pub fn draw(host: &mut dyn ServerHost, at: [i32; 3], aspect: &str, amount: i32) -> i32 {
    let Some(mut game) = Game::new(host) else {
        return 0;
    };
    let dimension = game.level.dimension_id().to_owned();
    let tracked: Vec<([i32; 3], bool)> = {
        let mut list = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
        let mut used = Vec::new();
        list.retain(|(d, p, source)| {
            if *d != dimension || !game.is_loaded(*p) {
                return true;
            }
            if alive(&mut game, *p, *source) {
                used.push((*p, *source));
                true
            } else {
                false
            }
        });
        used
    };
    let mut net = Network::default();
    let mut relays = Vec::new();
    for &(p, source) in &tracked {
        if source {
            let charge = game
                .native_with_mod_block_entity(p, |e| machine::get::<Charge>(&e.nbt, CHARGE_KEY))
                .flatten();
            if let Some(charge) = charge.filter(|c| c.on) {
                let i = net.add_source(p, unpack(&charge.base));
                net.sources[i].vis = unpack(&charge.vis);
            }
        } else {
            let state = game
                .native_with_mod_block_entity(p, |e| machine::get::<RelayState>(&e.nbt, KEY))
                .flatten()
                .unwrap_or_default();
            relays.push((p, state.colour));
        }
    }
    let sight = |a: [i32; 3], b: [i32; 3]| clear(&game, a, b);
    for (p, colour) in relays {
        net.add_relay(p, colour, &sight);
    }
    for i in 0..net.relays.len() {
        net.link(i, &sight);
    }
    let mut want = AspectList::new();
    want.add(aspect, amount);
    let got = net.draw(at, &want).amount(aspect);
    for s in &net.sources {
        let vis = pack(&s.vis);
        game.native_with_mod_block_entity(s.pos, |e| {
            let mut charge: Charge = machine::get(&e.nbt, CHARGE_KEY)?;
            charge.vis = vis.clone();
            machine::put(&mut e.nbt, CHARGE_KEY, &charge);
            Some(())
        });
    }
    got
}

fn feed_wand(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let table = [pos[0], pos[1] - 1, pos[2]];
    let Some(mut wand) = worktable::wand_at(host, table) else {
        return;
    };
    if (0..PRIMALS.len()).all(|i| wand.vis[i] >= wand.capacity()) {
        return;
    }
    for (i, tag) in PRIMALS.iter().enumerate() {
        let room = (wand.capacity() - wand.vis[i]).min(5);
        if room > 0 {
            wand.vis[i] += draw(host, pos, tag, room);
        }
    }
    worktable::store_wand(host, table, &wand);
}

fn cycle_colour(game: &mut Game<'_>, pos: [i32; 3]) {
    game.native_with_mod_block_entity(pos, |e| {
        let mut state: RelayState = machine::get(&e.nbt, KEY).unwrap_or_default();
        state.colour = match state.colour {
            None => Some(0),
            Some(5) => None,
            Some(c) => Some(c + 1),
        };
        machine::put(&mut e.nbt, KEY, &state);
        Some(())
    });
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos) != VIS_RELAY {
        return;
    }
    if !game.held().is_some_and(|s| s.item == WAND) {
        return;
    }
    cycle_colour(&mut game, pos);
    cancel(event);
    game.sync(pos);
}

pub struct RelayPart;

#[mod_api::horizon_part]
impl BlockPart for RelayPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for RelayPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == VIS_RELAY || event.block == CHARGE_RELAY {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let charger = {
            let Some(game) = Game::new(host) else {
                return;
            };
            if game.game_time().rem_euclid(EVERY) == 0 {
                track(game.level.dimension_id(), event.pos, false);
            }
            game.native_block(event.pos) == CHARGE_RELAY
        };
        if charger {
            feed_wand(host, event.pos);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("vis_relay")
        .blocks(&["vis_relay", "vis_charge_relay"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, RelayPart) {
        log::error!("thaumrust_4 vis relay: {error:?}");
    }
}
