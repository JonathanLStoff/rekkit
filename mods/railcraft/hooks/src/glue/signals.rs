//! Railcraft's signals on the world: each tile's pairs and aspect, the switch lever and motor, and the tuner and
//! surveyor that pair them. The rules are `rail::signal`; this file reads and writes the world.

use super::owner;
use super::{id, screens};
use mod_api::*;
use rail::signal::{
    Aspect, BoxCart, Capacitor, Found, Link, PAIR_CHECK, Pos, Rails, Step, Stored, SwitchMotor,
    TRACK_CHECK, Tile, box_aspect, box_bounds, controller_aspect, distant_aspect, dual_distant,
    locate_track, max_pairings, most_restrictive, pair_aspect, survey, tune,
};
use rekkit_hooks::bridge::{custom_data, remove_custom_data, set_custom_data};
use rekkit_hooks::conduit::neighbor_mask;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const BLOCKS: [&str; 10] = [
    "block_signal",
    "block_signal_dual",
    "signal_distant",
    "signal_distant_dual",
    "switch_lever",
    "switch_motor",
    "signal_box_controller",
    "signal_box_receiver",
    "signal_box_capacitor",
    "signal_box_block_relay",
];

/// The vanilla rails: the four ids of `minecraft:rails` (the tag is not readable here), as `tracks.rs` lists them.
const RAILS: [&str; 4] = [
    "minecraft:rail",
    "minecraft:powered_rail",
    "minecraft:detector_rail",
    "minecraft:activator_rail",
];

/// The signal update rate: the Java's interval is not in the notes (UNSURE), so a block signal searches its box
/// every 4 ticks, offset by its position so the partners do not all search on one tick.
const SEARCH_EVERY: i64 = 4;

/// What a signal tile keeps in its block entity.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// A controller's receivers, or a receiver's controllers.
    pairs: Vec<Pos>,
    /// A block signal's or relay's paired block signal or relay.
    blocks: Vec<Pos>,
    /// The track found for a block signal.
    track: Option<Pos>,
    /// Ticks until the next pairing check.
    check: u32,
    /// Ticks until the next track check.
    track_check: u32,
    /// The lever's toggle.
    switch: bool,
    /// The switch motor's switch aspect: its state in `rail::signal::SwitchMotor`.
    active: bool,
    /// What the switch motor throws, as set when its aspect last changed (`switchAspect || powered`).
    thrown: bool,
    /// The aspect a switch motor was given by its controller, by name.
    aspect: Option<String>,
    /// The aspects a switch motor throws on, one bit per aspect in Aspect order (its screen's toggles).
    /// None: the original's default, red.
    switch_on: Option<u8>,
    /// A capacitor's count of ticks left.
    charge: u32,
    /// Whether a neighbouring receiver or relay was emitting on the last tick, to charge a capacitor on its edge.
    fed: bool,
    /// A block signal's or relay's aspect toward each partner, by name, from its last tick.
    aspects: Vec<(Pos, String)>,
}

#[derive(Clone, Copy)]
struct Part;

struct Device;

/// The tiles of the blocks, by block id.
fn tile_of(name: &str) -> Option<Tile> {
    Some(match name.strip_prefix("railcraft:")? {
        "block_signal" => Tile::BlockSignal,
        "block_signal_dual" => Tile::DualBlockSignal,
        "signal_distant" => Tile::Distant,
        "signal_distant_dual" => Tile::DualDistant,
        "switch_lever" => Tile::SwitchLever,
        "switch_motor" => Tile::SwitchMotor,
        "signal_box_controller" => Tile::BoxController,
        "signal_box_receiver" => Tile::BoxReceiver,
        "signal_box_capacitor" => Tile::BoxCapacitor,
        "signal_box_block_relay" => Tile::BoxBlockRelay,
        _ => return None,
    })
}

fn aspect_of(name: &str) -> Option<Aspect> {
    Some(match name {
        "green" => Aspect::Green,
        "yellow" => Aspect::Yellow,
        "red" => Aspect::Red,
        "blink_yellow" => Aspect::BlinkYellow,
        "blink_red" => Aspect::BlinkRed,
        "off" => Aspect::Off,
        _ => return None,
    })
}

fn aspect_name(aspect: Aspect) -> &'static str {
    match aspect {
        Aspect::Green => "green",
        Aspect::Yellow => "yellow",
        Aspect::Red => "red",
        Aspect::BlinkYellow => "blink_yellow",
        Aspect::BlinkRed => "blink_red",
        Aspect::Off => "off",
    }
}

/// The side a block signal gets its facing from when placed: the direction the player faces.
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// Reads the block entity's saved state; nothing is written.
fn read(game: &mut Game, pos: Pos) -> Kept {
    game.native_with_mod_block_entity(pos, |other| {
        machine::load::<Kept>(&other.nbt).unwrap_or_default()
    })
    .unwrap_or_default()
}

/// Changes the block entity's saved state at `pos`.
fn edit(game: &mut Game, pos: Pos, change: impl FnOnce(&mut Kept)) {
    game.native_with_mod_block_entity(pos, |other| {
        let mut kept = machine::load::<Kept>(&other.nbt).unwrap_or_default();
        change(&mut kept);
        machine::store(&mut other.nbt, &kept);
    });
}

/// Sets a block state property when it differs, in a loaded chunk only. A box's output is its aspect, so a box
/// whose aspect changes tells its neighbours.
fn show(game: &mut Game, pos: Pos, property: &str, aspect: Aspect) {
    let name = aspect_name(aspect);
    if !game.is_loaded(pos) || game.native_block_property(pos, property).as_deref() == Some(name) {
        return;
    }
    game.native_set_block_property(pos, property, name);
    if game.native_block(pos).starts_with("railcraft:signal_box") {
        game.native_update_signal_neighbors(pos);
    }
}

/// Whether a box tile links to a neighbour, as `TileBoxBase.connectToBoxAt`: a controller or capacitor links to a
/// receiver or relay (what transfers an aspect), a receiver or relay to a controller or capacitor (what receives one).
fn links_to(me: &str, other: &str) -> bool {
    let transfers = matches!(
        other,
        "railcraft:signal_box_receiver" | "railcraft:signal_box_block_relay"
    );
    let receives = matches!(
        other,
        "railcraft:signal_box_controller" | "railcraft:signal_box_capacitor"
    );
    match me {
        "railcraft:signal_box_controller" | "railcraft:signal_box_capacitor" => transfers,
        "railcraft:signal_box_receiver" | "railcraft:signal_box_block_relay" => receives,
        _ => false,
    }
}

/// Writes a box's links (north, east, south, west) and whether something is above it (`up`: the cap is drawn only
/// when nothing is). Each property is written on its own, so the aspect and the pairs are kept.
fn sync_box(game: &mut Game, pos: Pos, me: &str) {
    let links = neighbor_mask(pos, |_, at| links_to(me, &game.native_block(at)));
    let above = game.native_block([pos[0], pos[1] + 1, pos[2]]);
    let up = !matches!(
        above.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    );
    let flag = |on: bool| if on { "true" } else { "false" };
    use rekkit_core::side::Direction::{East, North, South, West};
    for (key, dir) in [
        ("north", North),
        ("east", East),
        ("south", South),
        ("west", West),
    ] {
        game.native_set_block_property(pos, key, flag(links.is_connected(dir)));
    }
    game.native_set_block_property(pos, "up", flag(up));
}

/// Gives a receiver the aspect of one of its controllers: the property of the pair's index in the receiver's
/// own list. A switch motor has no aspect state, so it keeps the aspect itself.
fn push(game: &mut Game, receiver: Pos, controller: Pos, aspect: Aspect) {
    if !game.is_loaded(receiver) {
        return;
    }
    let index = read(game, receiver)
        .pairs
        .iter()
        .position(|at| *at == controller)
        .unwrap_or(0);
    match tile_of(&game.native_block(receiver)) {
        Some(Tile::SwitchMotor) => edit(game, receiver, |kept| {
            kept.aspect = Some(aspect_name(aspect).to_owned())
        }),
        Some(Tile::DualBlockSignal) => show(game, receiver, "aspect2", aspect),
        Some(Tile::DualDistant) if index >= 1 => show(game, receiver, "aspect2", aspect),
        Some(_) => show(game, receiver, "aspect", aspect),
        None => {}
    }
}

/// The carts in the box between two track positions: the minecarts among the entities it overlaps.
fn carts_in(game: &Game, a: Pos, b: Pos) -> Vec<BoxCart> {
    let (min, max) = box_bounds(a, b);
    let Some(entities) =
        game.level
            .entities_in(&*game.host, min.map(f64::from), max.map(f64::from))
    else {
        return Vec::new();
    };
    entities
        .into_iter()
        .filter(|entity| game.host.minecart(*entity).is_some())
        .filter_map(|entity| {
            Some(BoxCart {
                pos: entity.position(&*game.host)?,
                motion: entity.velocity(&*game.host)?,
            })
        })
        .collect()
}

/// The world behind the track search, as `rail::signal` asks it.
struct World<'g, 'a>(&'g Game<'a>);

impl Rails for World<'_, '_> {
    fn rail_at(&self, pos: Pos) -> bool {
        let name = self.0.native_block(pos);
        RAILS.contains(&name.as_str())
            || (name.starts_with("railcraft:") && name.ends_with("_track"))
    }

    fn loaded(&self, pos: Pos) -> bool {
        self.0.is_loaded(pos)
    }

    fn carts_at(&self, pos: Pos) -> Vec<BoxCart> {
        carts_in(self.0, pos, pos)
    }
}

/// Adds `pos` to a list of pairs, dropping the oldest past `max`.
fn add(list: &mut Vec<Pos>, pos: Pos, max: u8) {
    if !list.contains(&pos) {
        list.push(pos);
    }
    while list.len() > usize::from(max) {
        list.remove(0);
    }
}

/// What a partner answers for `me` (`SignalBlock#determineAspect`: `other.getSignalAspectForPair(me)`).
/// A plain block signal always says GREEN (`SignalBlockSimple#getSignalAspectForPair`). A relay says the
/// most restrictive of its aspects toward its other partners, as cached on its last tick
/// (`SignalBlockRelay#getSignalAspectForPair`), so a chain of relays never asks itself.
fn pair_answer(game: &mut Game, partner: Pos, me: Pos) -> Aspect {
    if tile_of(&game.native_block(partner)) != Some(Tile::BoxBlockRelay) {
        return Aspect::Green;
    }
    read(game, partner)
        .aspects
        .iter()
        .filter(|(at, _)| *at != me)
        .filter_map(|(_, name)| aspect_of(name))
        .fold(Aspect::Green, |acc, a| most_restrictive(Some(acc), Some(a)))
}

/// Each partner's aspect toward this signal: its own track against the partner's answer. None while a
/// partner is in an unloaded chunk.
fn pair_aspects(game: &mut Game, me: Pos, kept: &Kept) -> Option<Vec<(Pos, Aspect)>> {
    let mut out = Vec::new();
    for &partner in &kept.blocks {
        if !game.is_loaded(partner) {
            return None;
        }
        let theirs = read(game, partner).track;
        let mine = match (kept.track, theirs) {
            (Some(mine), Some(theirs)) => {
                box_aspect(mine, Some(theirs), &carts_in(game, mine, theirs))
            }
            _ => Aspect::Red,
        };
        let answer = pair_answer(game, partner, me);
        out.push((partner, pair_aspect(Link::Paired, mine, Some(answer))));
    }
    Some(out)
}

/// What the signal shows: the most restrictive of its partners' aspects, or blinking red unpaired.
fn shown(pairs: &[(Pos, Aspect)]) -> Aspect {
    if pairs.is_empty() {
        return Aspect::BlinkRed;
    }
    pairs.iter().fold(Aspect::Green, |acc, (_, a)| {
        most_restrictive(Some(acc), Some(*a))
    })
}

/// A box controller's aspect: powered or not, combined with the box tiles next to it.
fn box_aspect_of(game: &Game, pos: Pos) -> Aspect {
    // Boxes give each other no redstone (`isPoweringTo`): they pass their aspects on instead.
    let powered = Direction::ALL.into_iter().any(|side| {
        let [x, y, z] = pos;
        let at = match side {
            Direction::Down => [x, y - 1, z],
            Direction::Up => [x, y + 1, z],
            Direction::North => [x, y, z - 1],
            Direction::South => [x, y, z + 1],
            Direction::West => [x - 1, y, z],
            Direction::East => [x + 1, y, z],
        };
        !game.native_block(at).starts_with("railcraft:signal_box")
            && game.level.signal(&*game.host, at, side).unwrap_or(0) > 0
    });
    let next: Vec<Aspect> = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]]
        .into_iter()
        .map(|d| [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]])
        .filter(|at| game.native_block(*at).starts_with("railcraft:signal_box"))
        .filter_map(|at| {
            game.native_block_property(at, "aspect")
                .as_deref()
                .and_then(aspect_of)
        })
        .collect();
    controller_aspect(powered, Aspect::Red, Aspect::Green, &next)
}

/// One tick of a signal tile: its pairs, its track, its aspect, and what it passes on.
fn tick_signal(game: &mut Game, pos: Pos, tile: Tile, kept: &mut Kept) {
    if kept.check == 0 {
        kept.check = PAIR_CHECK;
        // A partner that is gone is dropped; one in an unloaded chunk keeps its pair.
        let alive = |game: &Game, at: &Pos| {
            !game.is_loaded(*at) || tile_of(&game.native_block(*at)).is_some()
        };
        kept.pairs.retain(|at| alive(game, at));
        kept.blocks.retain(|at| alive(game, at));
    } else {
        kept.check -= 1;
    }
    match tile {
        Tile::BlockSignal | Tile::DualBlockSignal | Tile::BoxBlockRelay => {
            if kept.track_check == 0 {
                kept.track_check = TRACK_CHECK;
                match locate_track(&World(&*game), pos) {
                    Found::Track(at) => kept.track = Some(at),
                    Found::Missing => kept.track = None,
                    Found::Unknown => {}
                }
            } else {
                kept.track_check -= 1;
            }
            let offset: i64 = pos.iter().map(|v| i64::from(*v)).sum();
            if (game.game_time() + offset).rem_euclid(SEARCH_EVERY) == 0
                && let Some(pairs) = pair_aspects(game, pos, kept)
            {
                let aspect = shown(&pairs);
                kept.aspects = pairs
                    .iter()
                    .map(|(at, a)| (*at, aspect_name(*a).to_string()))
                    .collect();
                show(game, pos, "aspect", aspect);
                if tile != Tile::DualBlockSignal {
                    for &receiver in kept.pairs.clone().iter() {
                        push(game, receiver, pos, aspect);
                    }
                }
            }
        }
        Tile::BoxController => {
            let aspect = box_aspect_of(game, pos);
            show(game, pos, "aspect", aspect);
            for &receiver in kept.pairs.clone().iter() {
                push(game, receiver, pos, aspect);
            }
        }
        Tile::BoxCapacitor => {
            // A receiver or relay that is emitting charges it, on the edge when it starts to emit.
            let fed = [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ]
            .into_iter()
            .map(|d| [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]])
            .any(|at| {
                matches!(
                    game.native_block(at).as_str(),
                    "railcraft:signal_box_receiver" | "railcraft:signal_box_block_relay"
                ) && game.native_block_property(at, "aspect").as_deref() == Some("green")
            });
            let mut cap = Capacitor {
                ticks: kept.charge,
                ..Capacitor::default()
            };
            if fed && !kept.fed {
                cap.trigger(true);
            }
            kept.fed = fed;
            let notify = cap.tick();
            kept.charge = cap.ticks;
            show(game, pos, "aspect", cap.aspect());
            if notify {
                game.native_update_signal_neighbors(pos);
            }
        }
        Tile::SwitchMotor => {
            let aspect = kept
                .aspect
                .as_deref()
                .and_then(aspect_of)
                .unwrap_or(Aspect::Off);
            let powered = game.native_neighbor_signal(pos) > 0;
            let mut motor = SwitchMotor {
                active: kept.active,
            };
            let on = switch_on(kept.switch_on);
            if let Some(thrown) = motor.tick(aspect, &on, powered) {
                kept.active = motor.active;
                kept.thrown = thrown;
            }
        }
        Tile::Distant if kept.pairs.is_empty() => {
            // Paired receivers hold what `push` gave them from their controller.
            show(game, pos, "aspect", distant_aspect(Link::Unpaired, None));
        }
        Tile::DualDistant => {
            // Each side is the aspect `push` gave it, from its pair's index; a side with no pair blinks red.
            let held = |property: &str| {
                game.native_block_property(pos, property)
                    .as_deref()
                    .and_then(aspect_of)
            };
            let top = if kept.pairs.is_empty() {
                None
            } else {
                held("aspect")
            };
            let bottom = if kept.pairs.len() >= 2 {
                held("aspect2")
            } else {
                None
            };
            let (top, bottom) = dual_distant(top, bottom);
            show(game, pos, "aspect", top);
            show(game, pos, "aspect2", bottom);
        }
        _ => {}
    }
}

/// The track the surveyor and tuner store: its position and whether the tile is still there.
fn stored_at(game: &mut Game, pos: Pos) -> (Option<Tile>, bool) {
    (tile_of(&game.native_block(pos)), game.is_loaded(pos))
}

/// The pairing an item holds, as its custom data: the position of its first tile.
fn held_pos(map: &HashMap<String, String>) -> Option<Pos> {
    let get = |key: &str| map.get(key)?.parse::<i32>().ok();
    Some([
        get("railcraft_x")?,
        get("railcraft_y")?,
        get("railcraft_z")?,
    ])
}

const KEYS: [&str; 3] = ["railcraft_x", "railcraft_y", "railcraft_z"];

fn hold(stack: &mut ItemStack, pos: Option<Pos>) {
    for key in KEYS {
        remove_custom_data(stack, key);
    }
    if let Some(pos) = pos {
        let map: HashMap<String, String> = KEYS
            .iter()
            .zip(pos)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        set_custom_data(stack, &map, None);
    }
}

/// Stored pairing state as `rail::signal` wants it.
fn stored(game: &mut Game, held: Option<Pos>) -> Option<Stored> {
    let pos = held?;
    let (tile, loaded) = stored_at(game, pos);
    let track = read(game, pos).track;
    Some(Stored {
        tile: tile.unwrap_or(Tile::BlockSignal),
        exists: tile.is_some(),
        loaded,
        track,
    })
}

/// Pairs a controller with a receiver, both ways.
fn pair_tiles(game: &mut Game, controller: Pos, receiver: Pos) {
    let c_max = tile_of(&game.native_block(controller)).map_or(1, max_pairings);
    let r_max = tile_of(&game.native_block(receiver)).map_or(1, max_pairings);
    edit(game, controller, |kept| {
        add(&mut kept.pairs, receiver, c_max)
    });
    edit(game, receiver, |kept| {
        add(&mut kept.pairs, controller, r_max)
    });
}

/// Pairs two block tiles (block signals or relays), both ways.
fn pair_blocks(game: &mut Game, one: Pos, two: Pos) {
    let max = |game: &mut Game, at| tile_of(&game.native_block(at)).map_or(1, max_pairings);
    let (a, b) = (max(game, one), max(game, two));
    edit(game, one, |kept| add(&mut kept.blocks, two, a));
    edit(game, two, |kept| add(&mut kept.blocks, one, b));
}

/// Whether a switch throws: the lever's toggle, or what the motor last threw (`switchAspect || powered`, set when
/// its aspect changes). The switch tracks ask this on their own tick (`tracks.rs`).
pub fn thrown(game: &mut Game, pos: Pos) -> Option<bool> {
    match tile_of(&game.native_block(pos))? {
        Tile::SwitchLever => Some(read(game, pos).switch),
        Tile::SwitchMotor => Some(read(game, pos).thrown),
        _ => None,
    }
}

/// The tuner: pairs controllers with receivers.
struct Tuner;

/// The surveyor: pairs block signals and relays.
struct Surveyor;

fn say(game: &mut Game, line: &str) {
    game.native_chat(line);
}

/// Runs an item's use on a block: the item's stored first tile and what the tap does with it.
fn use_item(
    host: &mut dyn ServerHost,
    event: &UseOnEvent<'_>,
    surveying: bool,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let pos = event.pos;
    let tapped = tile_of(&game.native_block(pos))?;
    let mut item = event.stack.clone();
    let held = held_pos(&custom_data(&item));
    let step = if surveying {
        let stored = stored(&mut game, held);
        let rails = World(&game);
        let track = match locate_track(&rails, pos) {
            Found::Track(at) => Some(at),
            _ => None,
        };
        survey(&rails, stored, tapped, held == Some(pos), track)
    } else {
        let stored = stored(&mut game, held);
        tune(stored, tapped, held == Some(pos))
    };
    match step {
        Step::Start => {
            hold(&mut item, Some(pos));
            say(
                &mut game,
                if surveying {
                    "Signal block survey started."
                } else {
                    "Pairing started."
                },
            );
        }
        Step::Stop => {
            hold(&mut item, None);
            say(
                &mut game,
                if surveying {
                    "Signal block survey abandoned."
                } else {
                    "Pairing stopped."
                },
            );
        }
        Step::Paired => {
            let first = held.unwrap_or(pos);
            if surveying {
                pair_blocks(&mut game, first, pos);
            } else if tile_of(&game.native_block(first)).is_some_and(rail::signal::is_controller) {
                pair_tiles(&mut game, first, pos);
            } else {
                pair_tiles(&mut game, pos, first);
            }
            hold(&mut item, None);
            say(
                &mut game,
                if surveying {
                    "Successfully defined signal block."
                } else {
                    "Paired."
                },
            );
        }
        Step::Gone => {
            hold(&mut item, None);
            say(
                &mut game,
                "The first signal no longer exists; the item is cleared.",
            );
        }
        Step::Unloaded => {
            hold(&mut item, None);
            say(
                &mut game,
                "The first signal is not in a loaded chunk; the item is cleared.",
            );
        }
        Step::NoTrack => say(&mut game, "No rail found near that signal."),
        Step::Refused => {
            if surveying {
                say(&mut game, "Signal block is not valid.");
            }
        }
    }
    let new = game.stack(&item);
    game.set_held(&new);
    game.answer()
}

#[mod_api::horizon_part]
impl ItemPart for Tuner {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        use_item(host, event, false)
    }
}

#[mod_api::horizon_part]
impl ItemPart for Surveyor {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        use_item(host, event, true)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let mut names = Vec::new();
    for name in BLOCKS {
        let key = r.block_key(&id(name));
        r.block_part(key, Part);
        names.push(name);
    }
    let kind = r.block_entity_type("signal").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&kind, Device) {
        log::error!("railcraft:signal: {error:?}");
    }
    if let Some(sheet) = screens::sheet("switch_motor") {
        screens::container(r, "switch_motor", sheet, [&[], &[], &[]]);
    }
    let tuner = r.item_key(&id("signal_tuner"));
    r.item_part(tuner, Tuner);
    let surveyor = r.item_key(&id("signal_surveyor"));
    r.item_part(surveyor, Surveyor);
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    /// The four signal heads turn to the player when placed, as `TileSignalBase#onBlockPlacedBy`.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let name = BlockMetadata::name(&states, event.state.block()).unwrap_or_default();
        if !matches!(
            name,
            "railcraft:block_signal"
                | "railcraft:block_signal_dual"
                | "railcraft:signal_distant"
                | "railcraft:signal_distant_dual"
        ) {
            return None;
        }
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    /// Boxes and lamps carry redstone only through their aspect; the others carry none.
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    /// A receiver or relay emits while it shows green (its power-on aspect by default), a capacitor while it is red.
    /// Neighbouring boxes ignore it (`box_aspect_of`).
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let states = level.block_states();
        let name = BlockMetadata::name(&states, event.state.block()).unwrap_or_default();
        let aspect = level
            .state_property(event.state, "aspect")
            .and_then(aspect_of);
        let emits = match name {
            "railcraft:signal_box_receiver" | "railcraft:signal_box_block_relay" => {
                aspect == Some(Aspect::Green)
            }
            "railcraft:signal_box_capacitor" => aspect == Some(Aspect::Red),
            _ => false,
        };
        if emits {
            event.signal = i32::from(rail::signal::POWER);
        }
    }

    /// A click on a lever toggles it. Other signal tiles do nothing to a bare hand (a motor's screen needs a crowbar).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?;
        let pos = event.click.pos;
        match tile_of(&game.native_block(pos)) {
            Some(Tile::SwitchLever) => {}
            // Without an answer the engine opens the motor's menu, and a tuner in hand never pairs it.
            Some(Tile::SwitchMotor) => return Some(InteractionResult::Pass),
            _ => return None,
        }
        edit(&mut game, pos, |kept| kept.switch = !kept.switch);
        game.answer()
    }

    /// A crowbar in hand opens a switch motor's aspect screen (`TileSwitchMotor#blockActivated`).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main {
            return None;
        }
        let held = click.stack?;
        let mut game = Game::new(host)?;
        if game.item_id(held.item()) != CROWBAR
            || tile_of(&game.native_block(click.pos)) != Some(Tile::SwitchMotor)
        {
            return None;
        }
        let player = game.host.player(click.player)?;
        if !game.open_menu(click.pos, player) {
            return None;
        }
        game.damage_held(1);
        Some(InteractionResult::Success)
    }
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
        let sheet = screens::sheet(short(event.block))?;
        Some(screens::screen(sheet))
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if short(event.block) != "switch_motor" {
            return;
        }
        let Some(sheet) = screens::sheet("switch_motor") else {
            return;
        };
        screens::draw(sheet, event);
        let bits = shown_bits(host, event.pos);
        let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
        for (bit, ([x, y, _, _], label)) in TOGGLES.iter().enumerate() {
            let colour = if bits & (1 << bit) != 0 {
                LABEL
            } else {
                OFF_TEXT
            };
            page.text(label, [x + 4.0, y + 6.0], colour);
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if short(event.block) != "switch_motor" {
            return None;
        }
        let at = event.at;
        TOGGLES
            .iter()
            .position(|(rect, _)| inside(*rect, at))
            .map(|bit| bit as i32)
    }

    /// A toggle flips its aspect's bit in the saved switch-on aspects.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.context.pos;
        if tile_of(&game.native_block(pos)) != Some(Tile::SwitchMotor) {
            return;
        }
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let bits = kept.switch_on.unwrap_or(1 << 4);
        if let Ok(bit) = u8::try_from(event.context.id)
            && usize::from(bit) < TOGGLES.len()
        {
            kept.switch_on = Some(bits ^ (1 << bit));
        }
        machine::store(&mut event.entity.nbt, &kept);
        game.sync(pos);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut kept = machine::load::<Kept>(&event.entity.nbt).unwrap_or_default();
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let name = game.native_block(pos);
        if name.starts_with("railcraft:signal_box") {
            sync_box(&mut game, pos, &name);
        }
        let Some(tile) = tile_of(&name) else {
            return;
        };
        let before = kept.clone();
        tick_signal(&mut game, pos, tile, &mut kept);
        if kept != before {
            machine::store(&mut event.entity.nbt, &kept);
        }
    }
}

const CROWBAR: &str = "railcraft:crowbar";
/// The screen's five toggles: the id is the aspect's bit (Aspect order), with its rectangle and label
/// (GuiAspectAction: Green, Blink Yellow, Yellow, Blink Red, Red).
const TOGGLES: [([f32; 4], &str); 5] = [
    ([7.0, 35.0, 50.0, 20.0], "Green"),
    ([12.0, 60.0, 70.0, 20.0], "Blink Yellow"),
    ([63.0, 35.0, 50.0, 20.0], "Yellow"),
    ([94.0, 60.0, 70.0, 20.0], "Blink Red"),
    ([119.0, 35.0, 50.0, 20.0], "Red"),
];
const OFF_TEXT: u32 = 0x0077_7777;

/// The block name without its namespace.
fn short(block: &str) -> &str {
    block.strip_prefix("railcraft:").unwrap_or(block)
}

fn inside([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

/// The saved switch-on bits the screen shows (red only, by default).
fn shown_bits(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> u8 {
    let kept = (|| {
        let level = host.client_session().client_level()?;
        let nbt = host.block_entity(level, pos?)?.data(host)?;
        Some(machine::load::<Kept>(&nbt).unwrap_or_default())
    })();
    kept.and_then(|kept| kept.switch_on).unwrap_or(1 << 4)
}

/// The aspects a switch motor throws on, from its bits.
fn switch_on(bits: Option<u8>) -> Vec<Aspect> {
    const ORDER: [Aspect; 6] = [
        Aspect::Green,
        Aspect::BlinkYellow,
        Aspect::Yellow,
        Aspect::BlinkRed,
        Aspect::Red,
        Aspect::Off,
    ];
    let bits = bits.unwrap_or(1 << 4);
    ORDER
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| bits >> bit & 1 == 1)
        .map(|(_, aspect)| aspect)
        .collect()
}
