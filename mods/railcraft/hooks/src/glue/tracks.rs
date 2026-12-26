//! Every track: one block each, on the game's own rail.

use super::carts;
use super::id;
use super::locomotive;
use super::owner;
use super::screens;
use super::signals;
use mod_api::*;
use rail::locomotive::{Mode, Speed};
use rail::rail::{Pos, ends, next, powered};
use rail::switch::{self, Set, Side, Throw};
use rail::track::{self, Act, Cart, Gauge, Hold, Lock, State, TRACKS, Track, Wish};
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, PoisonError};

/// Tracks whose surroundings changed, with their world, to be looked at when its tick ends.
static STALE: Mutex<Vec<(LevelDimension, Pos)>> = Mutex::new(Vec::new());
/// More tracks than one change of redstone can reach.
const MOST_LOOKS: usize = 4096;

/// What a track remembers in its block entity.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    lock: Lock,
    /// A gate opened by hand.
    open: bool,
    /// Ticks a detector still gives its signal.
    signal: u8,
    /// `TrackLauncher`, `TrackPriming` and `TrackEmbarking`: the number set on their screen.
    setting: Option<u16>,
    /// The cart a coupler saw last.
    waiting: Option<u128>,
    /// A switch's lock and spring, and the timers they run.
    throw: Throw,
    /// A cart passed over this switch's lock or spring point since its last tick.
    seen_lock: bool,
    seen_spring: bool,
}

#[derive(Clone, Copy)]
struct Part(&'static Track);

impl Part {
    /// Suspended and disposal track, which hang from the track beside them.
    fn hangs(&self) -> bool {
        matches!(self.0.name, "suspended" | "disposal")
    }
}

/// `Block.UPDATE_KNOWN_SHAPE`: written without telling the blocks around it.
const KNOWN_SHAPE: i32 = 16;
const SOLID: rail::rail::Cell = rail::rail::Cell::Block { solid_top: true };

/// A crowbar screen with no slots, as the original's `GuiBasic` (176x88).
const fn setting_sheet(block: &'static str, title: &'static str) -> screens::Sheet {
    screens::Sheet {
        block,
        title,
        texture: "railcraft:gui/gui_basic",
        size: [176.0, 88.0],
        slots: &[],
        gauges: &[],
        bars: &[],
        flame: None,
        readout: screens::Readout::None,
        inventory_y: 88.0,
        inventory_label: false,
    }
}

/// A track whose crowbar opens a number screen; the number is `Kept.setting`.
struct Setting {
    act: Act,
    sheet: screens::Sheet,
    /// The least and most the number may be, and the one a track starts with.
    min: u16,
    default: u16,
    max: u16,
    /// Each button's x (its row is at y 50, 30 wide) and the step it adds, by button id.
    buttons: &'static [(f32, i32)],
    /// The text with `{}` for the number: at (61, 25), or centred at y 25.
    label: &'static str,
    centred: bool,
}

const FOUR: &[(f32, i32)] = &[(13.0, -10), (53.0, -1), (93.0, 1), (133.0, 10)];
const TWO: &[(f32, i32)] = &[(53.0, -1), (93.0, 1)];

/// The launcher, priming and embarking tracks' screens.
static SETTINGS: [Setting; 3] = [
    Setting {
        act: Act::Launcher,
        sheet: setting_sheet("launcher_track", "Launcher Track"),
        min: 5,
        default: 5,
        // The config's default `force.max` (tweaks.tracks.launch); the port reads no config.
        max: 30,
        buttons: FOUR,
        label: "Force = {}",
        centred: false,
    },
    Setting {
        act: Act::Priming,
        sheet: setting_sheet("priming_track", "Priming Track"),
        min: 0,
        default: 80,
        max: 500,
        buttons: FOUR,
        label: "Fuse = {} ticks",
        centred: true,
    },
    Setting {
        act: Act::Embarking,
        sheet: setting_sheet("embarking_track", "Embarking Track"),
        min: 1,
        default: 2,
        max: 5,
        buttons: TWO,
        label: "Radius = {}",
        centred: true,
    },
];

/// The setting of a track's act, if its crowbar opens a number screen.
fn setting_of(act: Act) -> Option<&'static Setting> {
    SETTINGS.iter().find(|setting| setting.act == act)
}

/// The setting of a track block, such as `railcraft:launcher_track`.
fn setting_of_block(block: &str) -> Option<&'static Setting> {
    let name = block.strip_prefix("railcraft:")?.strip_suffix("_track")?;
    setting_of(track::find(name)?.act)
}

/// The number on a track's screen, as the server kept it.
fn shown(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<u16> {
    let level = host.client_session().client_level()?;
    let nbt = host.block_entity(level, pos?)?.data(host)?;
    machine::load::<Kept>(&nbt).unwrap_or_default().setting
}

struct Device;

fn block(track: &Track) -> String {
    id(&format!("{}_track", track.name))
}

fn track_at(game: &Game, pos: Pos) -> Option<&'static Track> {
    let id = game.native_block(pos);
    let name = id.strip_prefix("railcraft:")?.strip_suffix("_track")?;
    track::find(name)
}

fn is(game: &Game, pos: Pos, property: &str) -> bool {
    game.native_block_property(pos, property).as_deref() == Some("true")
}

/// Sets a property if it is another; true if it changed.
fn set(game: &mut Game, pos: Pos, property: &str, value: bool) -> bool {
    is(game, pos, property) != value
        && game.native_set_block_property(pos, property, &value.to_string())
}

fn keeps(act: Act) -> bool {
    matches!(
        act,
        Act::Boarding { .. }
            | Act::Holding { .. }
            | Act::Lockdown { .. }
            | Act::Switch
            | Act::Wye
            | Act::GatedOneWay
            | Act::Launcher
            | Act::Priming
            | Act::Embarking
            | Act::Coupler
            | Act::Detector
    )
}

/// The gate and the one-way gate are told apart from tracks that do nothing by their name.
fn is_gate(track: &Track) -> bool {
    track.name.starts_with("gated")
}

pub fn register(r: &mut dyn Registrar) {
    let mut kept = Vec::new();
    for track in &TRACKS {
        let key = r.block_key(&block(track));
        r.block_part(key, Part(track));
        if keeps(track.act) || is_gate(track) {
            kept.push(format!("{}_track", track.name));
        }
    }
    for setting in SETTINGS.iter() {
        screens::container(r, setting.sheet.block, &setting.sheet, [&[], &[], &[]]);
    }
    let names: Vec<&str> = kept.iter().map(String::as_str).collect();
    let kind = r.block_entity_type("track").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&kind, Device) {
        log::error!("railcraft:track: {error:?}");
    }
}

fn stale(dimension: LevelDimension, pos: Pos) {
    let mut stale = STALE.lock().unwrap_or_else(PoisonError::into_inner);
    let one = (dimension, pos);
    if !stale.contains(&one) {
        stale.push(one);
    }
}

pub fn stopped() {
    STALE.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// Looks at the redstone of every track beside which something changed.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut game = Game::at(host, level);
    let own = game.level.dimension_id().to_owned();
    let mut due: Vec<Pos> = STALE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extract_if(.., |(dimension, _)| dimension.key().id() == own)
        .map(|(_, pos)| pos)
        .collect();
    let mut looks = 0;
    while let Some(pos) = due.pop().filter(|_| looks < MOST_LOOKS) {
        looks += 1;
        let Some(track) = track_at(&game, pos) else {
            continue;
        };
        // Those with a block entity look in their own tick.
        let Some(reach) = track.power.filter(|_| !track.locks() && !is_gate(track)) else {
            continue;
        };
        let on = powered(pos, reach, &|at| {
            let same = track_at(&game, at).is_some_and(|other| other.name == track.name);
            let shape = same.then(|| game.native_block_property(at, "shape"))??;
            Some((shape, game.native_neighbor_signal(at) > 0))
        });
        if set(&mut game, pos, "powered", on) && reach > 0 {
            let shape = game.native_block_property(pos, "shape");
            let ends = shape.and_then(|shape| ends(&shape));
            due.extend(ends.into_iter().flatten().flat_map(|step| next(pos, step)));
        }
    }
}

fn kept<R>(game: &mut Game, pos: Pos, f: impl FnOnce(&mut Kept) -> R) -> Option<R> {
    game.native_with_mod_block_entity(pos, |entity| {
        let mut state = machine::load::<Kept>(&entity.nbt).unwrap_or_default();
        let out = f(&mut state);
        machine::store(&mut entity.nbt, &state);
        out
    })
}

/// `TrackSpeed#isTrackSafeForHighSpeed`: fast track, or nothing, goes on at both ends.
fn is_safe(game: &Game, pos: Pos, ends: [Pos; 2]) -> bool {
    ends.iter().all(|step| {
        [0, 1, -1].iter().any(|up| {
            let at = [pos[0] + step[0], pos[1] + up, pos[2] + step[2]];
            track_at(game, at).is_some_and(|track| track.gauge == Gauge::Speed)
                || game.native_block(at) == "minecraft:air"
        })
    })
}

/// The vanilla rails: every `BlockRailBase`, which is what Railcraft's `alr.e_` test accepts (the four ids
/// of `minecraft:rails`; the tag itself is not readable from a `LevelHost`).
const RAILS: [&str; 4] = [
    "minecraft:rail",
    "minecraft:powered_rail",
    "minecraft:detector_rail",
    "minecraft:activator_rail",
];

/// Whether the original's rule holds the track at `pos`. Its shape is not read, so either way of running counts.
fn held(level: &dyn LevelHost, pos: Pos) -> bool {
    use rail::rail::{Orient, supported};
    let world = |at: Pos| cell(level, at);
    [Orient::NorthSouth, Orient::EastWest]
        .into_iter()
        .any(|way| supported(&world, pos, way))
}

/// What a tile is, for the track support rule. A tile with no state is in an unloaded chunk.
fn cell(level: &dyn LevelHost, pos: Pos) -> rail::rail::Cell {
    use rail::rail::Cell;
    let Some(state) = level.block_state(pos) else {
        return Cell::Unloaded;
    };
    let states = level.block_states();
    let name = BlockMetadata::name(&states, state.block()).unwrap_or_default();
    if name == "minecraft:air" {
        Cell::Air
    } else if RAILS.contains(&name) || (name.starts_with("railcraft:") && name.ends_with("_track"))
    {
        Cell::Track
    } else {
        Cell::Block {
            solid_top: states.is_solid_render(state) == Some(true),
        }
    }
}

fn is_solid(game: &Game, pos: Pos) -> bool {
    let state = game.level.block_state(&*game.host, pos);
    state.and_then(|state| game.host.block_states().is_solid_render(state)) == Some(true)
}

/// The way out of a wall at one end, forward or back.
fn out_of_wall(game: &Game, pos: Pos, ends: [Pos; 2]) -> f64 {
    let wall = |step: Pos| is_solid(game, [pos[0] + step[0], pos[1], pos[2] + step[2]]);
    match (wall(ends[1]), wall(ends[0])) {
        (true, _) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    }
}

/// A cart passed over a track. Everything is told along the rail, forward.
/// The flags of a switch or wye, from its block state.
fn switch_set(game: &Game, pos: Pos, track: &Track) -> Set {
    Set {
        wye: track.act == Act::Wye,
        north_south: game.native_block_property(pos, "shape").as_deref() == Some("north_south"),
        reversed: is(game, pos, "reversed"),
        mirrored: is(game, pos, "mirrored"),
    }
}

fn step_to(pos: Pos, side: Side) -> Pos {
    let [dx, dy, dz] = side.step();
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

const SIDES: [Side; 4] = [Side::East, Side::West, Side::North, Side::South];

/// A cart on a corner of a switch or wye leaves by the end it does not come in by, at its speed.
/// `top` is the corner's speed cap (`SpeedControllerReinforced#getMaxSpeed`: 0.4 on a corner).
fn turn(game: &mut Game, entity: EntityRef, route: [Side; 2], top: f64) -> Option<()> {
    let [x, up, z] = entity.velocity(&*game.host)?;
    let into = |side: Side| {
        let [dx, _, dz] = side.step();
        x * f64::from(dx) + z * f64::from(dz) < 0.0
    };
    let [a, b] = route;
    let exit = if into(a) {
        b
    } else if into(b) {
        a
    } else {
        // The engine turned it already: only the cap is left to do.
        let speed = x.hypot(z);
        if speed > top {
            let part = top / speed;
            let _ = entity.set_velocity(game.host, [x * part, up, z * part]);
        }
        return Some(());
    };
    let [dx, _, dz] = exit.step();
    let speed = x.hypot(z).min(top);
    let _ = entity.set_velocity(
        game.host,
        [speed * f64::from(dx), up, speed * f64::from(dz)],
    );
    Some(())
}

/// Tells each switch or wye beside `pos` that a cart is on its lock or spring point, if `pos` is one.
/// `shortcut: the cart must be within 0.3 blocks of pos's middle, horizontally; the Java checks it in 3D.`
fn mark_switches(game: &mut Game, pos: Pos, entity: EntityRef) {
    let Some([x, _, z]) = entity.position(&*game.host) else {
        return;
    };
    let centre = [f64::from(pos[0]) + 0.5, f64::from(pos[2]) + 0.5];
    if (x - centre[0]).hypot(z - centre[1]) >= 0.3 {
        return;
    }
    for side in SIDES {
        let at = step_to(pos, side);
        let Some(track) = track_at(game, at).filter(|t| matches!(t.act, Act::Switch | Act::Wye))
        else {
            continue;
        };
        let set = switch_set(game, at, track);
        let lock = step_to(at, switch::lock_side(set)) == pos;
        let spring = step_to(at, switch::spring_side(set)) == pos;
        if lock || spring {
            kept(game, at, |kept| {
                kept.seen_lock |= lock;
                kept.seen_spring |= spring;
            });
        }
    }
}

/// `TrackSwitchBase#onBlockPlaced`: the axis and mirror from the rails beside it.
fn place_switch(game: &mut Game, pos: Pos) {
    let north_south = game.native_block_property(pos, "shape").as_deref() == Some("north_south");
    let rails = SIDES.map(|side| {
        let at = step_to(pos, side);
        track_at(game, at).is_some() || RAILS.contains(&game.native_block(at).as_str())
    });
    let (north_south, mirrored) = switch::placed(north_south, rails);
    let shape = if north_south {
        "north_south"
    } else {
        "east_west"
    };
    game.native_set_block_property(pos, "shape", shape);
    set(game, pos, "mirrored", mirrored);
    // `TrackSwitchBase#determineMirror`: a straight rail on the side it looks at turns east-west.
    if north_south {
        let at = step_to(pos, if mirrored { Side::West } else { Side::East });
        if game.native_block_property(at, "shape").as_deref() == Some("north_south") {
            game.native_set_block_property(at, "shape", "east_west");
        }
    }
}

fn pass(game: &mut Game, track: &Track, pos: Pos, entity: EntityRef) -> Option<()> {
    mark_switches(game, pos, entity);
    if matches!(track.act, Act::Switch | Act::Wye) {
        let route = switch::route(switch_set(game, pos, track), is(game, pos, "switched"));
        if !switch::straight(route) {
            let top = match track.gauge {
                Gauge::Reinforced | Gauge::Slow => track.top_speed(true, false),
                _ => f64::MAX,
            };
            return turn(game, entity, route, top);
        }
    }
    let shape = game.native_block_property(pos, "shape")?;
    let [x, up, z] = entity.velocity(&*game.host)?;
    let ends = ends(&shape);
    if let Some(ends) = ends {
        let way = [f64::from(ends[0][0]), f64::from(ends[0][2])];
        let at = entity.position(&*game.host)?;
        let middle = [f64::from(pos[0]) + 0.5, f64::from(pos[2]) + 0.5];
        let mut cart = Cart {
            along: x * way[0] + z * way[1],
            up,
            past: (at[0] - middle[0]) * way[0] + (at[2] - middle[1]) * way[1],
            high_speed: carts::data(game.host, entity).high_speed,
        };
        let before = cart;
        let state = State {
            powered: is(game, pos, if is_gate(track) { "open" } else { "powered" }),
            reversed: is(game, pos, "reversed"),
        };
        let wish = if is_gate(track) && !state.powered {
            // `TrackGated#blocksMovement`: a shut gate stands across the middle.
            if cart.along * cart.past < 0.0 {
                cart.along = 0.0;
            }
            None
        } else if track.locks() {
            // Its sprite also shows the ticks after the signal went.
            let state = State {
                powered: game.native_neighbor_signal(pos) > 0,
                ..state
            };
            let number = entity.uuid(game.host)?;
            let hold = kept(game, pos, |kept| {
                kept.lock.pass(track.act, state, number, &mut cart)
            })?;
            if matches!(track.act, Act::Lockdown { train: true }) && state.powered {
                locomotive::lock(game, entity);
            }
            (hold == Hold::Held && cart.past.abs() > 1.0e-3).then_some(Wish::Centre)
        } else {
            let safe = track.gauge == Gauge::Speed && is_safe(game, pos, ends);
            let pushes = match track.act {
                Act::Booster(_) => out_of_wall(game, pos, ends),
                _ => 0.0,
            };
            track::pass(track.act, state, safe, pushes, &mut cart)
        };
        let top = match track.gauge {
            // shortcut: the cut also takes the speed a cart would have back after the slow track
            Gauge::Slow => track.top_speed(false, false),
            Gauge::Speed if !cart.high_speed && track.act == Act::None => 0.39,
            _ => f64::MAX,
        };
        cart.along = cart.along.clamp(-top, top);
        if cart != before {
            let speed = [cart.along * way[0], cart.up, cart.along * way[1]];
            let _ = entity.set_velocity(game.host, speed);
        }
        if cart.high_speed != before.high_speed {
            carts::change(game.host, entity, |data| data.high_speed = cart.high_speed);
        }
        if let Some(wish) = wish {
            grant(game, pos, entity, wish, way);
        } else if track.gauge == Gauge::Reinforced || cart.high_speed {
            run_on(game, pos, entity, &shape, way, cart.along, track);
        }
    } else if track.gauge == Gauge::Slow {
        let top = track.top_speed(true, false);
        let speed = x.hypot(z);
        if speed > top {
            let part = top / speed;
            let _ = entity.set_velocity(game.host, [x * part, up, z * part]);
        }
    }
    Some(())
}

/// The engine moves no cart more than `track::TOP` a tick: on faster track it is put the rest of the way here, as
/// long as the same flat rail goes on.
fn run_on(
    game: &mut Game,
    pos: Pos,
    entity: EntityRef,
    shape: &str,
    way: [f64; 2],
    along: f64,
    track: &Track,
) -> Option<()> {
    let rest = along.abs().min(track.top_speed(false, false)) - track::TOP;
    if rest <= 0.0 || shape.starts_with("ascending") {
        return None;
    }
    let rest = rest.copysign(along);
    let [x, y, z] = entity.position(&*game.host)?;
    let to = [x + way[0] * rest, y, z + way[1] * rest];
    let next = [to[0].floor() as i32, pos[1], to[2].floor() as i32];
    let rail = next == pos
        || ((track_at(game, next).is_some() || RAILS.contains(&game.native_block(next).as_str()))
            && game.native_block_property(next, "shape").as_deref() == Some(shape));
    if rail {
        // A teleport stops the cart.
        let speed = entity.velocity(&*game.host)?;
        entity.teleport_to(game.host, to, None);
        let _ = entity.set_velocity(game.host, speed);
    }
    Some(())
}

/// The track's crowbar mode (`mode` property), as a count from 0.
/// The names of a locomotive or limiter track's `mode`, in the order of the locomotive's own list.
fn modes(act: Act) -> &'static [&'static str] {
    match act {
        Act::Locomotive => &["running", "idle", "shutdown"],
        _ => &["max", "slow", "slower", "slowest"],
    }
}

fn mode_index(game: &mut Game, pos: Pos, act: Act) -> usize {
    let mode = game.native_block_property(pos, "mode").unwrap_or_default();
    modes(act)
        .iter()
        .position(|name| *name == mode)
        .unwrap_or(0)
}

fn grant(game: &mut Game, pos: Pos, entity: EntityRef, wish: Wish, way: [f64; 2]) -> Option<()> {
    let [x, y, z] = entity.position(&*game.host)?;
    let middle = [f64::from(pos[0]) + 0.5, f64::from(pos[2]) + 0.5];
    match wish {
        Wish::Centre => {
            let at = if way[0] == 0.0 {
                [x, y, middle[1]]
            } else {
                [middle[0], y, z]
            };
            entity.teleport_to(game.host, at, None);
        }
        Wish::Dismount | Wish::Drop => {
            let riders = entity.passengers(&*game.host)?;
            if riders.is_empty() {
                return None;
            }
            entity.eject_passengers(game.host);
            carts::change(game.host, entity, |cart| {
                cart.no_boarding = track::NO_BOARDING;
            });
            if wish == Wish::Drop {
                for rider in riders {
                    rider.teleport_to(game.host, [middle[0], y - 2.0, middle[1]], None);
                }
            }
        }
        Wish::Launch => {
            let force = kept(game, pos, |kept| kept.setting)?.unwrap_or(5);
            let [vx, _, vz] = entity.velocity(&*game.host)?;
            let fast = |speed: f64| {
                if speed.abs() > 0.01 {
                    0.6_f64.copysign(speed)
                } else {
                    0.0
                }
            };
            let speed = [fast(vx), f64::from(force) * 0.1, fast(vz)];
            // The original's 1.5 and no more rails for the cart; the game's rails still catch it with one below.
            entity.teleport_to(game.host, [x, y + 2.0, z], None);
            let _ = entity.set_velocity(game.host, speed);
            carts::change(game.host, entity, |cart| cart.launched = Some(speed));
        }
        Wish::Prime => {
            let fuse = kept(game, pos, |kept| kept.setting)?.unwrap_or(80);
            let cart = game.host.minecart(entity)?;
            if cart.fuse(&*game.host).is_none_or(|fuse| fuse < 0) {
                cart.prime_fuse(game.host);
                entity.set_fuse(game.host, i32::from(fuse));
            }
        }
        Wish::Couple => {
            let own = entity.uuid(game.host)?;
            let other = kept(game, pos, |kept| kept.waiting.replace(own))??;
            if other != own {
                let other = game.host.entity_by_uuid(EntityUuid(other))?;
                carts::link(game.host, other, entity);
            }
        }
        Wish::Uncouple => carts::unlink(game.host, entity),
        Wish::Signal => {
            kept(game, pos, |kept| kept.signal = track::DETECTOR_TICKS)?;
            detect(game, pos, true);
        }
        Wish::Board => board(game, pos, entity)?,
        Wish::Whistle => locomotive::whistle(game, entity),
        Wish::SetMode => {
            let index = mode_index(game, pos, Act::Locomotive);
            locomotive::set_mode(game, entity, Mode::ALL[index % Mode::ALL.len()]);
        }
        Wish::SetSpeed => {
            let index = mode_index(game, pos, Act::Limiter);
            locomotive::set_speed(game, entity, Speed::ALL[index % Speed::ALL.len()]);
        }
        Wish::IdleLocomotive => {
            locomotive::force_idle(game, entity, rail::locomotive::TRACK_IDLE);
        }
    }
    Some(())
}

fn detect(game: &mut Game, pos: Pos, on: bool) {
    if set(game, pos, "powered", on) {
        game.native_update_signal_neighbors(pos);
        game.native_update_signal_neighbors([pos[0], pos[1] - 1, pos[2]]);
    }
}

/// `TrackEmbarking`: one of the creatures near an empty cart gets in.
fn board(game: &mut Game, pos: Pos, cart: EntityRef) -> Option<()> {
    let data = carts::data(game.host, cart);
    if data.no_boarding > 0 || !cart.passengers(&*game.host)?.is_empty() {
        return None;
    }
    let area = f64::from(kept(game, pos, |kept| kept.setting)?.unwrap_or(2));
    let low = [0, 1, 2].map(|i| f64::from(pos[i]) - area);
    let high = [0, 1, 2].map(|i| f64::from(pos[i]) + 1.0 + area);
    let near = game.level.entities_in(&*game.host, low, high)?;
    let mut near: Vec<EntityRef> = near
        .into_iter()
        .filter(|one| *one != cart && game.host.living(*one).is_some())
        .filter(|one| one.is_passenger(&*game.host) == Some(false))
        .collect();
    let pick = usize::try_from(game.game_time()).unwrap_or(0) % near.len().max(1);
    let rider = (!near.is_empty()).then(|| near.swap_remove(pick))?;
    rider.start_riding(game.host, cart, true);
    Some(())
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn rail_flexible(&self, _: &dyn LevelHost, event: &mut RailFlexibleEvent) {
        event.flexible = self.0.curves;
    }

    fn rail_can_make_slopes(&self, _: &dyn LevelHost, event: &mut RailCanMakeSlopesEvent) {
        event.can = self.0.slopes;
    }

    fn rail_direction(&self, level: LevelSide<'_>, event: &mut RailDirectionEvent<'_>) {
        // `TrackSwitch#getBasicRailMetadata`, `TrackWye#...`: with no cart the base shape stands.
        if matches!(self.0.act, Act::Switch | Act::Wye) && event.cart.is_some() {
            let host: &dyn LevelHost = match level {
                LevelSide::Server(host) | LevelSide::Client(host) => host,
            };
            let flag = |key| host.state_property(event.state, key) == Some("true");
            let set = Set {
                wye: self.0.act == Act::Wye,
                north_south: host.state_property(event.state, "shape") == Some("north_south"),
                reversed: flag("reversed"),
                mirrored: flag("mirrored"),
            };
            let route = switch::route(set, flag("switched"));
            *event.shape = match switch::shape_name(route) {
                "north_south" => RailShape::NorthSouth,
                "east_west" => RailShape::EastWest,
                "south_east" => RailShape::SouthEast,
                "south_west" => RailShape::SouthWest,
                "north_west" => RailShape::NorthWest,
                _ => RailShape::NorthEast,
            };
        }
        if self.0.act == Act::Junction {
            // Straight on, the way the cart goes.
            *event.shape = match event.cart.and_then(carts::heading) {
                Some([x, z]) if x.abs() > z.abs() => RailShape::EastWest,
                _ => RailShape::NorthSouth,
            };
        }
    }

    fn minecart_pass(&self, host: &mut dyn ServerHost, event: &mut MinecartPassEvent) {
        let BlockPos { x, y, z } = event.pos;
        let cart = event.entity;
        let Some(level) = cart.level(&*host) else {
            return;
        };
        pass(&mut Game::at(host, level), self.0, [x, y, z], cart);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        stale(event.dimension, [x, y, z]);
        Flow::Continue
    }

    /// The engine drops every rail without a solid block below, unless a hook has changed the rail's state
    /// first. So a track that hangs from its neighbours flips `held`, without telling anyone.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        stale(event.dimension, [x, y, z]);
        if self.hangs() && cell(level, [x, y - 1, z]) != SOLID && held(level, [x, y, z]) {
            let was = level.state_property(event.state, "held") == Some("true");
            let now = if was { "false" } else { "true" };
            level.set_block_property([x, y, z], "held", now, KNOWN_SHAPE);
        }
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        if !self.hangs() {
            return None;
        }
        let BlockPos { x, y, z } = event.pos;
        let (pos, world) = ([x, y, z], |at: Pos| cell(level, at));
        Some(match (cell(level, pos), self.0.act) {
            (rail::rail::Cell::Track, _) => held(level, pos),
            (_, Act::Disposal) => rail::rail::disposal_may_place(&world, pos),
            _ => rail::rail::suspended_may_place(&world, pos),
        })
    }

    /// Forward is away from the one who lays it.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if matches!(self.0.act, Act::Switch | Act::Wye) {
            place_switch(&mut Game::at(host, event.level), event.pos);
        }
        let look = event.placer.and_then(|placer| placer.rotation(&*host));
        if let Some([yaw, _]) = look.filter(|_| self.0.reversible) {
            let quarter = (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
            set(
                &mut Game::at(host, event.level),
                event.pos,
                "reversed",
                quarter < 2,
            );
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main {
            return None;
        }
        let held = click.stack;
        let mut game = Game::new(host)?.with_player(click.player, held);
        let crowbar = game.held().is_some_and(|held| held.item == id("crowbar"));
        used(&mut game, self.0, click.pos, crowbar).then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?;
        // Without an answer the engine opens the settings screen, and a minecart in hand is never placed.
        Some(if used(&mut game, self.0, event.click.pos, false) {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        })
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source |= self.0.act == Act::Detector;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if self.0.act == Act::Detector
            && level.state_property(event.state, "powered") == Some("true")
        {
            event.signal = 15;
        }
    }
}

/// A click on a track; true if it did something.
fn used(game: &mut Game, track: &Track, pos: Pos, crowbar: bool) -> bool {
    if crowbar && track.reversible {
        let reversed = is(game, pos, "reversed");
        set(game, pos, "reversed", !reversed);
    } else if crowbar && matches!(track.act, Act::Locomotive | Act::Limiter) {
        let names = modes(track.act);
        let next = (mode_index(game, pos, track.act) + 1) % names.len();
        game.native_set_block_property(pos, "mode", names[next]);
    } else if crowbar && setting_of(track.act).is_some() {
        let player = game.player().and_then(|id| game.host.player(id));
        if !player.is_some_and(|player| game.open_menu(pos, player)) {
            return false;
        }
    } else if is_gate(track) {
        kept(game, pos, |kept| kept.open ^= true);
        return true;
    } else {
        return false;
    }
    if !game.is_creative() {
        game.damage_held(1);
    }
    true
}

#[mod_api::horizon_part]
impl BlockPart for Device {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Device {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(&setting_of_block(event.block)?.sheet))
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let Some(setting) = setting_of_block(event.block) else {
            return;
        };
        screens::draw(&setting.sheet, event);
        let number = shown(host, event.pos).unwrap_or(setting.default);
        let mut page = Page::new(
            event.draw,
            event.origin,
            setting.sheet.texture,
            setting.sheet.size,
        );
        for &(x, step) in setting.buttons {
            page.button([x, 50.0, 30.0, 20.0], &format!("{step:+}"));
        }
        let text = setting.label.replace("{}", &number.to_string());
        if setting.centred {
            page.title(&text, setting.sheet.size[0], 25.0);
        } else {
            page.text(&text, [61.0, 25.0], LABEL);
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let setting = setting_of_block(event.block)?;
        let [x, y] = event.at;
        let button = setting
            .buttons
            .iter()
            .position(|&(left, _)| x >= left && x < left + 30.0 && (50.0..70.0).contains(&y))?;
        i32::try_from(button).ok()
    }

    /// A button moves the number by its step, kept within the track's range.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.context.pos;
        let Some(setting) = track_at(&game, pos).and_then(|track| setting_of(track.act)) else {
            return;
        };
        let Some(&(_, step)) = usize::try_from(event.context.id)
            .ok()
            .and_then(|button| setting.buttons.get(button))
        else {
            return;
        };
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let now = i32::from(kept.setting.unwrap_or(setting.default));
        let value = (now + step).clamp(i32::from(setting.min), i32::from(setting.max));
        kept.setting = u16::try_from(value).ok();
        machine::store(&mut event.entity.nbt, &kept);
        game.sync(pos);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut state = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let Some(track) = track_at(&game, pos) else {
            return;
        };
        if matches!(track.act, Act::Switch | Act::Wye) {
            // The thrown state goes into the block's `switched`, which the rails read.
            let thrown = SIDES
                .into_iter()
                .any(|side| signals::thrown(&mut game, step_to(pos, side)) == Some(true));
            let lock = std::mem::take(&mut state.seen_lock);
            let spring = std::mem::take(&mut state.seen_spring);
            state.throw.tick(lock, spring);
            set(&mut game, pos, "switched", state.throw.switched(thrown));
            machine::store(&mut event.entity.nbt, &state);
            return;
        }
        if track.locks() {
            let powered = game.native_neighbor_signal(pos) > 0;
            let cart = state.lock.cart.map(EntityUuid);
            let there = cart.is_none_or(|cart| game.host.entity_by_uuid(cart).is_some());
            let before = state.lock.clone();
            state.lock.tick(track.act, powered, there);
            set(&mut game, pos, "powered", state.lock.is_open(powered));
            if state.lock == before {
                return;
            }
        } else if is_gate(track) {
            let open = state.open || game.native_neighbor_signal(pos) > 0;
            if set(&mut game, pos, "open", open) {
                let at = pos.map(|v| f64::from(v) + 0.5);
                let sound = if open { "open" } else { "close" };
                game.play_sound(&format!("minecraft:block.fence_gate.{sound}"), at, 1.0, 1.0);
            }
            return;
        } else if state.signal > 0 {
            state.signal -= 1;
            if state.signal == 0 {
                detect(&mut game, pos, false);
            }
        } else {
            return;
        }
        machine::store(&mut event.entity.nbt, &state);
    }
}
