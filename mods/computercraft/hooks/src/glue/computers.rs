//! The computer blocks: their computers run here, in the server's tick.

use super::around::{self, Around};
use super::net::{self, Input, Shown};
use super::screen::Did;
use super::turtle::{ITEM, Memory, STATE, TURTLE};
use super::turtle_acts;
use cc::computer::{Computer, Signal};
use cc::files;
use cc::terminal::Terminal;
use cc::turtle::{FULL, Room, SCREEN, Turtle};
use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Block and item: the plain and the advanced computer.
const BLOCKS: [&str; 2] = ["computer", "advanced_computer"];
/// Instructions all computers together may take in a tick, and one of them (about 6 and 2 ms).
const ALL: i64 = 1_200_000;
const ONE: i64 = 400_000;
/// The item's data: the number of the computer it was.
pub const ID: &str = "computer_id";
pub const LABEL: &str = "label";
/// The states of the block's face.
const FACES: [&str; 3] = ["off", "on", "blinking"];

/// What a computer keeps in its block.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Kept {
    id: Option<u32>,
    label: Option<String>,
    on: bool,
}

struct Running {
    computer: Computer,
    /// What makes it a turtle.
    turtle: Option<Turtle>,
    level: LevelRef,
    /// Server tick it last ran in.
    seen: u64,
    /// Players who look at the screen, and what they were last shown.
    viewers: Vec<u128>,
    shown: Option<(bool, Terminal)>,
    outputs: [Signal; 6],
}

/// The dimension's name and the block.
pub type Place = (String, [i32; 3]);

#[derive(Default)]
struct Server {
    running: HashMap<Place, Running>,
    tick: u64,
    /// Instructions left in this tick.
    left: i64,
    /// Viewers whose turtle went on, and when its menu opens again.
    following: Vec<(u64, Place, LevelRef, u128)>,
}

static SERVER: LazyLock<Mutex<Server>> = LazyLock::new(Mutex::default);

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("computer").blocks(&BLOCKS).build();
    if let Err(error) = r.block_entity_part(&entity, Block) {
        log::error!("computercraft: {error:?}");
    }
}

/// Drops the computers whose block is gone or unloaded, and starts a new tick's count.
pub fn clean(host: &mut dyn ServerHost) {
    act(host);
    let tick = SERVER.lock().map_or(0, |server| server.tick);
    around::clean(tick);
    if let Ok(mut server) = SERVER.lock() {
        let tick = server.tick;
        // The files of a dropped computer are closed by turning it off.
        server.running.retain(|_, r| {
            let here = r.seen + 2 > tick;
            if !here {
                r.computer.turn_off();
            }
            here
        });
        server.tick += 1;
        server.left = ALL;
    }
}

/// The turtles' turn: they work after the blocks' own ticks, when every block is in its place.
fn act(host: &mut dyn ServerHost) {
    let turtles: Vec<(Place, LevelRef, Turtle)> = match SERVER.lock() {
        Ok(server) => server
            .running
            .iter()
            .filter(|(_, r)| r.seen + 2 > server.tick)
            .filter_map(|(place, r)| Some((place.clone(), r.level, r.turtle.clone()?)))
            .collect(),
        Err(_) => return,
    };
    for (place, level, old) in turtles {
        let mut game = Game::at(host, level);
        if game.native_block(place.1) != TURTLE {
            continue;
        }
        let mut turtle = old.clone();
        let step = turtle_acts::step(&mut game, place.1, &mut turtle);
        let to = (place.0.clone(), step.moved.unwrap_or(place.1));
        if let Ok(mut server) = SERVER.lock()
            && let Some(mut running) = server.running.remove(&place)
        {
            if let Some((number, done)) = step.said {
                let answer = vec![f64::from(number).into(), done.into()];
                running.computer.queue("turtle_response", answer);
            }
            running.turtle = Some(turtle.clone());
            if step.moved.is_some() {
                // The old menu closes by itself; the engine cannot put another in its place at once.
                let due = server.tick + 2;
                for viewer in std::mem::take(&mut running.viewers) {
                    server.following.push((due, to.clone(), level, viewer));
                }
            }
            server.running.insert(to.clone(), running);
        }
        // How long it is still busy is not kept.
        let busy = turtle.busy;
        turtle.busy = old.busy;
        if turtle != old {
            game.native_with_mod_block_entity(to.1, |entity| {
                machine::put(&mut entity.nbt, STATE, &turtle);
            });
            game.sync(to.1);
        }
        turtle.busy = busy;
        if to != place {
            around::moved(&place, &to);
            game.native_update_signal_neighbors(to.1);
        }
    }
    let due = match SERVER.lock() {
        Ok(mut server) => {
            let tick = server.tick;
            server.following.extract_if(.., |f| f.0 <= tick).collect()
        }
        Err(_) => Vec::new(),
    };
    for (_, place, level, viewer) in due {
        let mut game = Game::at(host, level);
        if let Some(player) = game.host.player(viewer) {
            open(&mut game, place.1, player);
        }
    }
}

pub fn stopped() {
    around::stopped();
    if let Ok(mut server) = SERVER.lock() {
        for running in server.running.values_mut() {
            running.computer.turn_off();
        }
        server.running.clear();
        server.following.clear();
    }
}

/// The world side (0 down to 5 east) at each side of a computer, by where its front is.
/// A turtle's left is its own; a computer's is that of who looks at its front (`getLocalSide`).
pub fn sides(front: Direction, turtle: bool) -> [Direction; 6] {
    let left = match front {
        Direction::South => Direction::West,
        Direction::West => Direction::North,
        Direction::East => Direction::South,
        _ => Direction::East,
    };
    let left = if turtle { left.opposite() } else { left };
    [
        Direction::Up,
        Direction::Down,
        front,
        front.opposite(),
        left,
        left.opposite(),
    ]
}

pub fn beside([x, y, z]: [i32; 3], to: Direction) -> [i32; 3] {
    match to {
        Direction::Down => [x, y - 1, z],
        Direction::Up => [x, y + 1, z],
        Direction::North => [x, y, z - 1],
        Direction::South => [x, y, z + 1],
        Direction::West => [x - 1, y, z],
        Direction::East => [x + 1, y, z],
    }
}

pub fn front(game: &Game, pos: [i32; 3]) -> Direction {
    let facing = game.native_block_property(pos, "facing");
    facing.and_then(|f| named(&f)).unwrap_or(Direction::North)
}

/// The world side a block state names.
pub fn named(side: &str) -> Option<Direction> {
    Some(match side {
        "down" => Direction::Down,
        "up" => Direction::Up,
        "north" => Direction::North,
        "south" => Direction::South,
        "west" => Direction::West,
        "east" => Direction::East,
        _ => return None,
    })
}

/// Does something with another block's computer. None: no computer there, or it is the one that runs now.
pub fn with<R>(place: &Place, act: impl FnOnce(&mut Computer) -> R) -> Option<R> {
    let mut server = SERVER.lock().ok()?;
    let running = server.running.get_mut(place)?;
    Some(act(&mut running.computer))
}

pub fn folder(game: &Game) -> Option<std::path::PathBuf> {
    Some(game.host.world_dir()?.join("computer"))
}

pub fn run(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let place = (game.level.dimension_id().to_string(), pos);
    let mut kept: Kept = machine::load(&entity.nbt).unwrap_or_default();
    // The computer is out of the list while it runs: what it does may ask about it again.
    let (taken, tick, budget) = {
        let Ok(mut server) = SERVER.lock() else {
            return;
        };
        let taken = server.running.remove(&place);
        (taken, server.tick, server.left.clamp(0, ONE))
    };
    let before = kept.clone();
    let mut running = taken.unwrap_or_else(|| {
        let block = game.native_block(pos);
        let coloured = block == "computercraft:advanced_computer";
        let turtle = (block == TURTLE)
            .then(|| machine::get::<Turtle>(&entity.nbt, STATE).unwrap_or_default());
        let [width, height] = if turtle.is_some() { SCREEN } else { [51, 19] };
        let id = kept.id.unwrap_or(0);
        let mut computer = Computer::new(id, coloured, turtle.is_some(), width, height);
        computer.label.clone_from(&kept.label);
        if kept.on {
            computer.turn_on();
        }
        Running {
            computer,
            turtle,
            level: game.level,
            seen: tick,
            viewers: Vec::new(),
            shown: None,
            outputs: Default::default(),
        }
    });
    running.level = game.level;
    let room = room(game, entity);
    let (computer, turtle) = (&mut running.computer, &mut running.turtle);
    let queued = turtle.clone();
    if computer.is_on() && kept.id.is_none() {
        // A computer gets its number and folder when it first starts.
        let new = folder(game).map(|all| files::new_id(&all, 0));
        match new {
            Some(Ok(id)) => kept.id = Some(id),
            other => log::error!("computercraft: no folder for a computer: {other:?}"),
        }
    }
    if let Some(id) = kept.id {
        computer.id = id;
        computer.folder = folder(game).map(|all| all.join(id.to_string()));
    }
    computer.time = game.native_day_time();
    let sides = sides(front(game, pos), turtle.is_some());
    for (side, direction) in sides.iter().enumerate() {
        let at = beside(pos, *direction);
        let signal = game.level.signal(&*game.host, at, *direction);
        let deaf = covered(turtle.as_ref(), side);
        let power = signal.filter(|_| !deaf).unwrap_or(0).clamp(0, 15) as u8;
        computer.set_input(side, Signal { power, bundled: 0 });
    }
    let mut around = Around {
        game,
        place: place.clone(),
        sides,
        tick,
        turtle: turtle.as_mut(),
        room,
    };
    computer.around = around.look(computer);
    let used = computer.tick(&mut around, budget);
    kept.on = computer.is_on();
    kept.label.clone_from(&computer.label);
    if *turtle != queued {
        machine::put(&mut entity.nbt, STATE, &*turtle);
    }
    let changed = running.outputs != computer.outputs;
    running.outputs = computer.outputs;
    let blinking = computer.term.blinking();
    let face = FACES[usize::from(kept.on) + usize::from(kept.on && blinking)];
    let turned = running.turtle.is_none()
        && game.native_block_property(pos, "screen").as_deref() != Some(face);
    if changed || turned {
        // The neighbours ask for the signals at once, so the computer has to be in the list.
        put(&place, running, tick, 0);
        if turned {
            game.native_set_block_property(pos, "screen", face);
        }
        if changed {
            game.native_update_signal_neighbors(pos);
        }
        let again = SERVER
            .lock()
            .ok()
            .and_then(|mut s| s.running.remove(&place));
        let Some(again) = again else { return };
        running = again;
    }
    show(game, pos, &mut running);
    if kept != before {
        machine::store(&mut entity.nbt, &kept);
    }
    put(&place, running, tick, used);
}

fn put(place: &Place, mut running: Running, tick: u64, used: i64) {
    if let Ok(mut server) = SERVER.lock() {
        running.seen = tick;
        server.left -= used;
        server.running.insert(place.clone(), running);
    }
}

fn picture(computer: &Computer, pos: [i32; 3], open: bool) -> Shown {
    let term = &computer.term;
    let blinks = computer.is_on() && term.blinking();
    Shown {
        x: pos[0],
        y: pos[1],
        z: pos[2],
        open,
        on: computer.is_on(),
        coloured: computer.colour,
        width: term.width,
        height: term.height,
        cursor_x: if blinks { term.x } else { -1 },
        cursor_y: if blinks { term.y } else { -1 },
        cursor_colour: term.text,
        cells: term.packed(),
        turtle: computer.turtle,
    }
}

/// Sends the screen to the viewers when it changed.
fn show(game: &mut Game, pos: [i32; 3], running: &mut Running) {
    let Some(senders) = net::SENDERS.get() else {
        return;
    };
    if running.viewers.is_empty() {
        running.shown = None;
        return;
    }
    let now = (running.computer.is_on(), &running.computer.term);
    if running
        .shown
        .as_ref()
        .is_some_and(|(on, term)| (*on, term) == now)
    {
        return;
    }
    running.shown = Some((now.0, now.1.clone()));
    let picture = picture(&running.computer, pos, false);
    running.viewers.retain(|uuid| {
        let player = game.host.player(*uuid);
        player.is_some_and(|player| senders.shown.send(game.host, player, &picture).is_ok())
    });
}

/// A player's key, click or command, already checked to come from close by.
pub fn input(dimension: &str, pos: [i32; 3], player: u128, input: &Input) {
    let Ok(mut server) = SERVER.lock() else {
        return;
    };
    let Some(running) = server.running.get_mut(&(dimension.to_string(), pos)) else {
        return;
    };
    let computer = &mut running.computer;
    match Did::from_number(input.what) {
        Some(Did::Key) => computer.key(input.a),
        Some(Did::Type) => input.text.chars().take(128).for_each(|c| computer.typed(c)),
        Some(Did::Click) if computer.colour => {
            computer.mouse("mouse_click", input.a.clamp(1, 3), input.b, input.c);
        }
        Some(Did::Drag) if computer.colour => {
            computer.mouse("mouse_drag", input.a.clamp(1, 3), input.b, input.c);
        }
        Some(Did::Scroll) if computer.colour => {
            computer.mouse("mouse_scroll", input.a.signum(), input.b, input.c);
        }
        Some(Did::Terminate) => computer.queue("terminate", Vec::new()),
        Some(Did::Reboot) => computer.restart(),
        Some(Did::Shutdown) => computer.turn_off(),
        Some(Did::Close) => running.viewers.retain(|v| *v != player),
        _ => {}
    }
}

/// A broken computer with a label takes its number along (`createFromComputer`).
pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(nbt) = level.block_entity_data(entity) else {
        return;
    };
    let Some(kept) = machine::load::<Kept>(&nbt) else {
        return;
    };
    if let Some(turtle) = machine::get::<Turtle>(&nbt, STATE) {
        // Its number and fuel are lost without a label.
        let memory = Memory {
            id: kept.id.filter(|_| kept.label.is_some()),
            sides: turtle.sides(),
            fuel: turtle.fuel,
            label: kept.label,
        };
        for drop in event.drops.iter_mut() {
            if ITEM.get() == Some(&drop.stack.item()) {
                memory.write(&mut drop.stack);
            }
        }
        return;
    }
    let (Some(id), Some(label)) = (kept.id, kept.label) else {
        return;
    };
    let data = HashMap::from([
        (ID.to_string(), id.to_string()),
        (LABEL.to_string(), label.clone()),
    ]);
    for drop in event.drops.iter_mut() {
        bridge::set_custom_data(&mut drop.stack, &data, Some(&label));
    }
}

/// What a placed computer was before.
pub fn remember(game: &mut Game, pos: [i32; 3], id: Option<u32>, label: Option<String>) {
    let kept = Kept {
        id,
        label,
        on: false,
    };
    game.native_with_mod_block_entity(pos, |entity| machine::store(&mut entity.nbt, &kept));
}

/// Turns the computer on and shows it to `player`.
pub fn open(game: &mut Game, pos: [i32; 3], player: PlayerRef) -> Option<()> {
    let place = (game.level.dimension_id().to_string(), pos);
    let (picture, turtle) = {
        let mut server = SERVER.lock().ok()?;
        let running = server.running.get_mut(&place)?;
        running.computer.turn_on();
        if !running.viewers.contains(&player.uuid()) {
            running.viewers.push(player.uuid());
        }
        let picture = picture(&running.computer, pos, true);
        (picture, running.turtle.is_some())
    };
    let senders = net::SENDERS.get()?;
    let _ = senders.shown.send(game.host, player, &picture);
    if turtle {
        game.open_menu(pos, player);
    }
    Some(())
}

/// Whether a peripheral of the turtle hides this side of it.
fn covered(turtle: Option<&Turtle>, side: usize) -> bool {
    let Some([left, right]) = turtle.map(Turtle::sides) else {
        return false;
    };
    let on = match side {
        4 => left,
        5 => right,
        _ => None,
    };
    on.is_some_and(|u| u.damage.is_none())
}

/// What a turtle's slots hold and can still take.
fn room(game: &Game, entity: &Entity) -> Room {
    std::array::from_fn(|slot| {
        let stack = entity.items.get(slot).and_then(Option::as_ref);
        stack.map_or((0, FULL), |stack| {
            let most = game
                .host
                .max_stack_size(stack.item())
                .unwrap_or(FULL)
                .min(FULL);
            (stack.count(), most.saturating_sub(stack.count()))
        })
    })
}

/// The redstone a computer gives.
pub fn signal(level: &dyn LevelHost, event: &mut BlockSignalEvent) {
    let Ok(server) = SERVER.lock() else { return };
    let dimension = event.dimension.key().to_string();
    let at = event.pos;
    let Some(running) = server.running.get(&(dimension, [at.x, at.y, at.z])) else {
        return;
    };
    let facing = level.state_property(event.state, "facing");
    let front = facing.and_then(named).unwrap_or(Direction::North);
    let turtle = running.turtle.as_ref();
    let mut sides = sides(front, turtle.is_some()).into_iter();
    if let Some(side) = sides.position(|d| d == event.face)
        && !covered(turtle, side)
    {
        event.signal = running.outputs[side].power.into();
    }
}

/// The state a block is placed in: its front to the player.
pub fn toward_player(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<BlockState> {
    let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
    let facing = ["north", "east", "south", "west"][quarter as usize];
    event
        .state
        .with(&level.block_states(), "facing", facing)
        .ok()
}

#[derive(Clone, Copy)]
struct Block;

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(toward_player(level, event))
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        signal(level, event);
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let mut data = event.stack.map(bridge::custom_data).unwrap_or_default();
        let Some(id) = data.remove(ID).and_then(|id| id.parse().ok()) else {
            return;
        };
        if let Some(mut game) = Game::new(host) {
            remember(&mut game, event.pos, Some(id), data.remove(LABEL));
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        open(&mut game, event.click.pos, player)?;
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        run(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }
}
