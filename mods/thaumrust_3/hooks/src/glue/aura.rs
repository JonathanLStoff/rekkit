//! The aura nodes of the world (`AuraManager`, `AuraWorldTicker`): saved with their level, ticked with it,
//! and what the rest of the mod does with them.
//!
//! Every function here works on the level the host is in: call it from that level's tick, block or command.
//! Without a level nothing happens, and the answer is the one of a level without nodes.
//!
//! The engine can split a level into regions, each with its own chunks and its own tick on its own thread. They
//! share the nodes of the level, and each part works those in its chunks. Only the server's own part has the
//! saved data of the level.

use mod_api::*;
use rekkit_core::util::XorShift64;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use tc::MOD_ID;
use tc::aspects::{aspect::Aspect, list::AspectList};
use tc::aura::exchange::{self, UPDATE_TICKS, Update};
use tc::aura::flux::{self, FluxEvent};
use tc::aura::node::{AuraNode, AuraNodes, NodeChange, NodeType};
use tc::worldgen::biomes::biome_info;

/// A flux event whose turn it is. It is off the queue already: one that fails is not tried again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DueEvent {
    /// The node it happens at and that [`pay`]s for it.
    pub key: u32,
    pub event: FluxEvent,
}

/// What came of a tick.
#[derive(Debug, Default, PartialEq)]
pub struct Ticked {
    /// What the players have to be told: all changes since the last tick, whoever made them.
    pub update: Update,
    pub event: Option<DueEvent>,
}

/// What the nodes ask of the level around them.
trait World {
    fn loaded(&self, x: i32, z: i32) -> bool;
    /// The aspect of the biome at a position.
    fn biome(&self, pos: [f64; 3]) -> Aspect;
}

struct InGame<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl World for InGame<'_> {
    fn loaded(&self, x: i32, z: i32) -> bool {
        self.level.is_loaded(self.host, [x * 16, 64, z * 16])
    }

    fn biome(&self, pos: [f64; 3]) -> Aspect {
        let block = pos.map(|c| c.floor() as i32);
        let biome = self.level.biome_at(self.host, block);
        biome.map_or(Aspect::Unknown, |biome| biome_info(&biome).aspect)
    }
}

/// How long a chunk's last turn is remembered: longer than one part of a level can be behind another.
const WORKED_TICKS: i64 = 200;

/// The nodes of one level, and what is not saved with them.
struct Store {
    nodes: AuraNodes,
    events: VecDeque<DueEvent>,
    /// What changed since the last tick.
    update: Update,
    /// The latest game time any part of the level has ticked at.
    last_tick: Option<i64>,
    /// The game time at which the nodes of a chunk last had their turn.
    worked: BTreeMap<(i32, i32), i64>,
    /// The game time of the last event.
    last_event: Option<i64>,
    rng: XorShift64,
    /// Whether the engine has to be told that the nodes changed.
    unsaved: bool,
}

impl Store {
    fn new(nodes: AuraNodes) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            nodes,
            events: VecDeque::new(),
            update: Update::default(),
            last_tick: None,
            worked: BTreeMap::new(),
            last_event: None,
            rng: XorShift64::new(now.map_or(1, |now| now.as_nanos() as u64)),
            unsaved: false,
        }
    }

    fn changed(&mut self, key: u32) {
        self.update.changed.insert(key);
        self.unsaved = true;
    }

    fn add(&mut self, level: i32, kind: NodeType, pos: [f64; 3]) -> u32 {
        let key = self.nodes.register(level, kind, pos);
        self.changed(key);
        key
    }

    fn change(&mut self, key: u32, change: &NodeChange) -> bool {
        let found = self.nodes.change(key, change);
        if found {
            self.changed(key);
        }
        found
    }

    fn delete(&mut self, key: u32) {
        if self.nodes.delete(key).is_some() {
            self.update.changed.remove(&key);
            self.update.deleted.push(key);
            self.unsaved = true;
        }
    }

    /// Lets `f` change the levels of the nodes that serve a position, and notes which it changed.
    fn trade(
        &mut self,
        pos: [f64; 3],
        world: &dyn World,
        f: impl FnOnce(&mut AuraNodes) -> bool,
    ) -> bool {
        let level = |nodes: &AuraNodes, key| nodes.get(key).map(|node| node.level);
        let near = self.nodes.within_base(pos, |x, z| world.loaded(x, z));
        let before: Vec<_> = near
            .into_iter()
            .map(|key| (key, level(&self.nodes, key)))
            .collect();
        let done = f(&mut self.nodes);
        for (key, old) in before {
            if level(&self.nodes, key) != old {
                self.changed(key);
            }
        }
        done
    }

    fn draw(&mut self, pos: [f64; 3], amount: i32, doit: bool, world: &dyn World) -> bool {
        self.trade(pos, world, |nodes| {
            nodes.draw_vis(pos, amount, doit, |x, z| world.loaded(x, z))
        })
    }

    fn give(&mut self, pos: [f64; 3], amount: i32, limit: Option<f32>, world: &dyn World) -> bool {
        self.trade(pos, world, |nodes| {
            nodes.give_vis(pos, amount, limit, |x, z| world.loaded(x, z))
        })
    }

    fn spill(&mut self, pos: [f64; 3], spilled: &AspectList, world: &dyn World) -> Option<u32> {
        let key = flux::spill(&mut self.nodes, pos, spilled, |x, z| world.loaded(x, z))?;
        self.changed(key);
        Some(key)
    }

    /// The nearest node, however far and loaded or not.
    fn nearest(&self, pos: [f64; 3]) -> Option<&AuraNode> {
        let distance = |node: &AuraNode| node.distance_sq(pos);
        self.nodes
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    /// The tick of a part of the level at this game time: the nodes in the chunks it holds, each once however
    /// often it is called. The changes go out with the first call of a game time. None if there is nothing to
    /// tell or do, as while the time stands still.
    fn tick(&mut self, time: i64, world: &dyn World) -> Option<Ticked> {
        let first = self.last_tick.is_none_or(|last| last < time);
        if first {
            self.last_tick = Some(time);
            self.worked.retain(|_, at| time - *at < WORKED_TICKS);
        }
        // By chunk and not for the level: the parts tick at the same time or one behind the other.
        let mut worked = std::mem::take(&mut self.worked);
        let ours = |x, z| worked.get(&(x, z)).is_none_or(|at| *at < time) && world.loaded(x, z);
        let now = time as u64;
        let has_turn = |key: u32| {
            now.wrapping_add(u64::from(key))
                .is_multiple_of(UPDATE_TICKS)
        };
        let due = self.nodes.iter().filter(|node| has_turn(node.key));
        let mut done_here: Vec<_> = due
            .map(AuraNode::chunk)
            .filter(|&(x, z)| ours(x, z))
            .collect();
        let done = exchange::tick(&mut self.nodes, now, &mut self.rng, ours, |pos| {
            world.biome(pos)
        });
        for &key in &done.changed {
            self.changed(key);
        }
        for key in done.deleted {
            self.update.changed.remove(&key);
            self.update.deleted.push(key);
            self.unsaved = true;
        }
        self.update.transfers.extend(done.transfers);

        // `checkFlux` is the end of a node's update, so it goes by the turns of `exchange::tick`.
        for node in self.nodes.iter() {
            let key = node.key;
            let (x, z) = node.chunk();
            if !has_turn(key) || !ours(x, z) {
                continue;
            }
            // It may have moved here from another chunk.
            done_here.push((x, z));
            if !node.flux.is_empty()
                && let Some(event) = flux::roll_event(&mut self.rng, &node.flux)
            {
                self.events.push_back(DueEvent { key, event });
            }
        }
        worked.extend(done_here.into_iter().map(|chunk| (chunk, time)));
        self.worked = worked;

        let event = self.next_event(time, world);
        if !first && event.is_none() {
            return None;
        }
        Some(Ticked {
            update: if first {
                std::mem::take(&mut self.update)
            } else {
                Update::default()
            },
            event,
        })
    }

    /// Takes one event off the queue, one in a game time. One whose node is gone does nothing, but had its turn;
    /// one whose node is in no chunk of this part waits.
    fn next_event(&mut self, time: i64, world: &dyn World) -> Option<DueEvent> {
        if self.last_event.is_some_and(|last| last >= time) {
            return None;
        }
        let next = self.events.iter().position(|due| {
            let chunk = self.nodes.get(due.key).map(AuraNode::chunk);
            chunk.is_none_or(|(x, z)| world.loaded(x, z))
        })?;
        self.last_event = Some(time);
        let due = self.events.remove(next)?;
        self.nodes.get(due.key).map(|_| due)
    }
}

/// The attachment's value. The engine hands out copies of a value: these share the one store, so that no
/// tick copies every node of the level.
#[derive(Clone)]
struct Shared(Arc<Mutex<Store>>);

impl Shared {
    fn new(nodes: AuraNodes) -> Self {
        Self(Arc::new(Mutex::new(Store::new(nodes))))
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

const NODES: &str = "nodes";

static AURA: AttachmentType<Shared> = AttachmentType {
    namespace: MOD_ID,
    name: "aura",
    default: || Shared::new(AuraNodes::new()),
    codec: Some(AttachmentCodec {
        encode: |shared| save(&shared.lock().nodes),
        decode: |saved| load(saved).map(Shared::new),
    }),
    copy_on_death: false,
    sync: false,
};

/// JSON in a byte array: a string tag ends at 65,535 bytes, which some hundred nodes fill.
fn save(nodes: &AuraNodes) -> Result<Compound, AttachmentError> {
    let bytes = serde_json::to_vec(nodes).map_err(|error| {
        log::error!("the aura nodes were not saved: {error}");
        AttachmentError::Decode
    })?;
    Ok([(NODES.into(), Tag::ByteArray(bytes))].into())
}

fn load(saved: &Compound) -> Result<AuraNodes, AttachmentError> {
    let Some(Tag::ByteArray(bytes)) = saved.get(&NODES.into()) else {
        return Err(AttachmentError::Decode);
    };
    serde_json::from_slice(bytes).map_err(|error| {
        log::error!("the aura nodes were not read: {error}");
        AttachmentError::Decode
    })
}

/// The dimensions opened in this run of the game: `remove_aura_nodes` has had its turn there.
static OPENED: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// The nodes of the open levels, for every part of a level: a region's own data of the level is empty. None
/// where the saved ones cannot be read.
static LIVE: Mutex<BTreeMap<String, Option<Shared>>> = Mutex::new(BTreeMap::new());

fn live() -> MutexGuard<'static, BTreeMap<String, Option<Shared>>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The nodes of the level the host is in, read from its data the first time.
fn shared(host: &mut dyn ServerHost) -> Option<Shared> {
    let dimension = host.dimension();
    if let Some(known) = live().get(dimension) {
        return known.clone();
    }
    let read = AURA.get(host, Holder::Level).ok();
    live().entry(dimension.to_string()).or_insert(read).clone()
}

/// `level_load`: the nodes are those the level has saved. Before its first chunk, so before it has regions.
pub fn level_opened(host: &mut dyn ServerHost, dimension: &str) {
    live().remove(dimension);
    // A level a mod opens can be another than the host's: its first tick reads the nodes.
    if host.dimension() == dimension {
        shared(host);
    }
}

/// `server_stopped`.
pub fn stopped() {
    live().clear();
}

/// Whether the host has the saved data of its level: the server's own part does, a region does not.
pub fn keeps_level(host: &mut dyn ServerHost) -> bool {
    !matches!(AURA.get_existing(host, Holder::Level), Ok(None))
}

/// Runs `f` on the nodes of the level the host is in. None without a level, or if its saved nodes cannot be
/// read; those are left as they are.
fn with<R>(host: &mut dyn ServerHost, f: impl FnOnce(&mut Store, &InGame<'_>) -> R) -> Option<R> {
    let dimension = host.dimension();
    let level = host.level(dimension)?;
    let shared = shared(host)?;
    let first = OPENED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(dimension);
    let remove = first && super::config::current(host.config_files()).remove_aura_nodes;

    let mut store = shared.lock();
    if remove {
        store.nodes.clear();
        store.unsaved = true;
    }
    Some(f(&mut store, &InGame { host, level }))
}

/// Gives the engine the nodes to save, if they changed. It encodes all of them at once, not when the world is
/// saved: so this is done once a tick and not at each change. A region has nothing to save them in: the
/// server's own part does it in its tick.
pub fn keep<S: AttachmentStore + ?Sized>(level: &mut S) {
    let Ok(Some(shared)) = AURA.get_existing(level, Holder::Level) else {
        return;
    };
    let unsaved = std::mem::take(&mut shared.lock().unsaved);
    if unsaved && let Err(error) = AURA.set(level, Holder::Level, shared) {
        log::error!("the aura nodes were not kept: {error:?}");
    }
}

/// Runs the nodes whose turn it is. Call it in each tick of the level, from every part of it.
pub fn tick(host: &mut dyn ServerHost) -> Option<Ticked> {
    let ticked = with(host, |store, world| {
        let now = world.level.game_time(world.host)?;
        store.tick(now, world)
    });
    keep(host);
    ticked.flatten()
}

/// Adds a node whose base is its level, and returns its key.
pub fn add_node(
    host: &mut dyn ServerHost,
    level: i32,
    kind: NodeType,
    pos: [f64; 3],
) -> Option<u32> {
    with(host, |store, _| store.add(level, kind, pos))
}

/// Draws vis from the nodes that serve a position, the nearest first, all or nothing. Without `doit` it only
/// tests. An amount of 0 is always granted.
pub fn draw_vis(host: &mut dyn ServerHost, pos: [f64; 3], amount: i32, doit: bool) -> bool {
    with(host, |store, world| store.draw(pos, amount, doit, world)).unwrap_or(amount <= 0)
}

/// Gives vis to the lowest node that serves a position, with a limit only to one below its base times it.
pub fn give_vis(host: &mut dyn ServerHost, pos: [f64; 3], amount: i32, limit: Option<f32>) -> bool {
    with(host, |store, world| store.give(pos, amount, limit, world)).unwrap_or(false)
}

/// Makes spilled aspects flux of the nearest node that serves the position, and returns its key.
pub fn spill_flux(host: &mut dyn ServerHost, pos: [f64; 3], spilled: &AspectList) -> Option<u32> {
    with(host, |store, world| store.spill(pos, spilled, world)).flatten()
}

/// The nearest loaded node in range that is not locked.
pub fn closest(host: &mut dyn ServerHost, pos: [f64; 3], range: f64) -> Option<u32> {
    with(host, |store, world| {
        let nodes = &store.nodes;
        nodes.closest_unlocked(pos, range, |x, z| world.loaded(x, z))
    })
    .flatten()
}

/// The loaded nodes no farther away than their base level (`getAurasWithin`).
pub fn within_base(host: &mut dyn ServerHost, pos: [f64; 3]) -> Vec<u32> {
    with(host, |store, world| {
        store.nodes.within_base(pos, |x, z| world.loaded(x, z))
    })
    .unwrap_or_default()
}

/// The keys of all nodes of the level, loaded or not.
pub fn all_keys(host: &mut dyn ServerHost) -> BTreeSet<u32> {
    with(host, |store, _| {
        store.nodes.iter().map(|node| node.key).collect()
    })
    .unwrap_or_default()
}

/// Whether a node, of this type if one is given, is near a block, loaded or not.
pub fn is_nearby(
    host: &mut dyn ServerHost,
    block: [i32; 3],
    range: i32,
    kind: Option<NodeType>,
) -> bool {
    with(host, |store, _| store.nodes.is_nearby(block, range, kind)).unwrap_or(false)
}

/// A copy of the nearest node, however far and loaded or not: for commands.
pub fn nearest(host: &mut dyn ServerHost, pos: [f64; 3]) -> Option<AuraNode> {
    with(host, |store, _| store.nearest(pos).cloned()).flatten()
}

/// A copy of a node.
pub fn node(host: &mut dyn ServerHost, key: u32) -> Option<AuraNode> {
    with(host, |store, _| store.nodes.get(key).cloned()).flatten()
}

/// Changes a node; false if it is gone.
pub fn change(host: &mut dyn ServerHost, key: u32, change: &NodeChange) -> bool {
    with(host, |store, _| store.change(key, change)).unwrap_or(false)
}

/// Takes the cost of a flux event that worked from its node; false if the node is gone.
pub fn pay(host: &mut dyn ServerHost, due: DueEvent) -> bool {
    with(host, |store, _| {
        let paid = flux::pay(&mut store.nodes, due.key, due.event);
        if paid {
            store.changed(due.key);
        }
        paid
    })
    .unwrap_or(false)
}

/// What an operator can do with nodes, to set up and test a place. The original has no commands.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {
    /// A node exactly at the whole coordinates.
    Add {
        level: i32,
        base: i32,
        kind: NodeType,
    },
    /// Removes the nodes that serve the position.
    Clear,
    /// Draws vis as a machine there would.
    Drain(i32),
    /// Adds flux to the nearest node, and answers how much of the aspect it has then.
    Flux(Aspect, i32),
    /// The nearest node's level; the first number of the answer.
    Level,
    /// All about the nearest node.
    Info,
    /// All about every node in this range, loaded or not, the nearest first.
    List(i32),
}

const COMMANDS: [&str; 7] = [
    "node add <pos:block_pos> <level:integer> <base:integer> [type:word]",
    "node clear <pos:block_pos>",
    "node drain <pos:block_pos> <amount:integer>",
    "node flux <pos:block_pos> <aspect:word> <amount:integer>",
    "node level <pos:block_pos>",
    "node info <pos:block_pos>",
    "node list <pos:block_pos> <range:integer>",
];

pub fn commands(event: &mut RegisterCommandsEvent<'_>) {
    for usage in COMMANDS {
        let command = Command::op(&format!("{MOD_ID} {usage}"), 2);
        event.commands.push(command);
    }
}

/// Runs a `node` command; false if it is another one.
pub fn run_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> bool {
    let command = &event.command;
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let [MOD_ID, "node", action] = words[..] else {
        return false;
    };
    let answer = order(command, action).and_then(|(order, block)| {
        let answer = with(host, |store, world| store.obey(order, block, world));
        answer.unwrap_or_else(|| Err("The aura of this dimension cannot be read".into()))
    });
    // The level of a command need not tick.
    keep(host);
    let told = match answer {
        Ok(line) => host.commands().feedback(Text::literal(line)),
        Err(line) => host.commands().failure(Text::literal(line)),
    };
    if let Err(error) = told {
        log::error!("a node command was not answered: {error:?}");
    }
    true
}

fn order(command: &CommandInvocation, action: &str) -> Result<(Order, [i32; 3]), String> {
    let number = |name: &str| match command.argument(name) {
        Some(CommandArgumentValue::Integer(number)) => Ok(*number),
        _ => Err(format!("No {name}")),
    };
    let word = |name: &str| match command.argument(name) {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    };
    let Some(CommandArgumentValue::BlockPos(block)) = command.argument("pos") else {
        return Err("No position".into());
    };
    let order = match action {
        "add" => Order::Add {
            level: number("level")?,
            base: number("base")?,
            kind: word("type").map_or(Ok(NodeType::Normal), kind_named)?,
        },
        "clear" => Order::Clear,
        "drain" => Order::Drain(number("amount")?),
        "flux" => {
            let key = word("aspect").unwrap_or_default();
            let aspect = Aspect::from_key(key).ok_or_else(|| format!("No aspect {key}"))?;
            Order::Flux(aspect, number("amount")?)
        }
        "level" => Order::Level,
        "info" => Order::Info,
        "list" => Order::List(number("range")?),
        _ => return Err(format!("No command {action}")),
    };
    Ok((order, *block))
}

fn kind_name(kind: NodeType) -> &'static str {
    match kind {
        NodeType::Normal => "normal",
        NodeType::Pure => "pure",
        NodeType::Dark => "dark",
        NodeType::Unstable => "unstable",
    }
}

fn kind_named(name: &str) -> Result<NodeType, String> {
    let mut kinds = NodeType::ALL.into_iter();
    kinds
        .find(|&kind| kind_name(kind) == name)
        .ok_or_else(|| format!("No node type {name}"))
}

impl Store {
    /// Does what a command says. The answer, or why not.
    fn obey(&mut self, order: Order, block: [i32; 3], world: &dyn World) -> Result<String, String> {
        let pos = block.map(f64::from);
        let nearest = self.nearest(pos).cloned().ok_or("No aura node");
        match order {
            Order::Add { level, base, kind } => {
                let key = self.add(base, kind, pos);
                self.change(key, &NodeChange::level(level.max(0) - base.max(0)));
                self.state(key)
            }
            Order::Clear => {
                let nodes = self.nodes.iter().filter(|node| node.serves(pos));
                let keys: Vec<u32> = nodes.map(|node| node.key).collect();
                for &key in &keys {
                    self.delete(key);
                }
                Ok(format!("Removed {} aura nodes", keys.len()))
            }
            Order::Drain(amount) => {
                if self.draw(pos, amount, true, world) {
                    self.state(nearest?.key)
                } else {
                    Err(format!("The nodes in reach do not have {amount} vis"))
                }
            }
            Order::Flux(aspect, amount) => {
                let key = nearest?.key;
                if amount != 0 {
                    let flux = [(aspect, amount)].into_iter().collect();
                    self.change(key, &flux::flux_change(flux));
                }
                let node = self.nodes.get(key).ok_or("No aura node")?;
                Ok(format!("{}: {}", aspect.key(), node.flux.amount(aspect)))
            }
            Order::Level => Ok(format!("Level {}", nearest?.level)),
            Order::Info => Ok(describe(&nearest?)),
            Order::List(range) => {
                let reach = f64::from(range.max(0)).powi(2);
                let mut nodes: Vec<&AuraNode> = self.nodes.iter().collect();
                nodes.retain(|node| node.distance_sq(pos) <= reach);
                nodes.sort_by(|a, b| a.distance_sq(pos).total_cmp(&b.distance_sq(pos)));
                let mut lines = vec![format!("{} aura nodes", nodes.len())];
                lines.extend(nodes.into_iter().map(describe));
                Ok(lines.join("\n"))
            }
        }
    }

    /// All about a node, as it is after a command.
    fn state(&self, key: u32) -> Result<String, String> {
        let node = self.nodes.get(key).ok_or("No aura node")?;
        Ok(describe(node))
    }
}

fn describe(node: &AuraNode) -> String {
    let [x, y, z] = node.pos;
    let mut text = format!(
        "Level {}, base {}, {}, at {x:.2} {y:.2} {z:.2}",
        node.level,
        node.base,
        kind_name(node.kind)
    );
    for (aspect, amount) in node.flux.iter() {
        text += &format!(", {} {amount}", aspect.key());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::aura::flux::EventSize;

    /// Loaded where x is not negative.
    struct Plain;

    impl World for Plain {
        fn loaded(&self, x: i32, _: i32) -> bool {
            x >= 0
        }
        fn biome(&self, _: [f64; 3]) -> Aspect {
            Aspect::Unknown
        }
    }

    const AT: [f64; 3] = [2.0, 1.0, 2.0];

    fn empty() -> Store {
        Store::new(AuraNodes::new())
    }

    fn flux_of(aspect: Aspect, amount: i32) -> NodeChange {
        flux::flux_change([(aspect, amount)].into_iter().collect())
    }

    fn level(store: &Store, key: u32) -> i32 {
        store.nodes.get(key).unwrap().level
    }

    fn obey(store: &mut Store, order: Order) -> Result<String, String> {
        store.obey(order, [2, 1, 2], &Plain)
    }

    #[test]
    fn a_reload_keeps_every_type_with_its_level_base_and_flux() {
        let mut store = empty();
        for kind in NodeType::ALL {
            let key = store.add(40, kind, AT);
            store.change(key, &NodeChange::level(10));
            store.change(key, &flux_of(Aspect::Evil, 100));
        }
        let nodes = store.nodes.clone();
        assert_eq!(nodes.len(), 4);
        assert!(nodes.iter().all(|node| (node.level, node.base) == (50, 40)));

        let mut saved = Attachments::default();
        let shared = Shared(Arc::new(Mutex::new(store)));
        AURA.set(&mut saved, Holder::Level, shared).unwrap();
        let mut again = Attachments::from_nbt(saved.to_nbt());
        let read = AURA.get(&mut again, Holder::Level).unwrap();
        assert_eq!(read.lock().nodes, nodes);
    }

    #[test]
    fn more_nodes_than_a_string_tag_holds_are_saved() {
        let mut nodes = AuraNodes::new();
        for x in 0..2000 {
            nodes.register(100, NodeType::Normal, [f64::from(x), 0.0, 0.0]);
        }
        assert_eq!(load(&save(&nodes).unwrap()).unwrap(), nodes);
        assert!(load(&Compound::default()).is_err());
    }

    #[test]
    fn a_change_is_seen_at_once_and_saved_when_kept() {
        let mut saved = Attachments::default();
        let shared = AURA.get(&mut saved, Holder::Level).unwrap();
        shared.lock().add(7, NodeType::Dark, AT);
        let seen = AURA.get(&mut saved, Holder::Level).unwrap();
        assert_eq!(seen.lock().nodes.len(), 1);
        keep(&mut saved);
        assert!(!seen.lock().unsaved);
        let mut again = Attachments::from_nbt(saved.to_nbt());
        let read = AURA.get(&mut again, Holder::Level).unwrap();
        assert_eq!(read.lock().nodes.len(), 1);
    }

    #[test]
    fn nodes_that_can_pay_only_a_part_pay_nothing() {
        let mut store = empty();
        let near = store.add(40, NodeType::Normal, AT);
        let far = store.add(40, NodeType::Normal, [5.0, 1.0, 2.0]);
        store.update = Update::default();
        assert!(!store.draw(AT, 81, true, &Plain));
        assert!(store.draw(AT, 80, false, &Plain));
        assert!(store.update.changed.is_empty());
        assert!(store.draw(AT, 50, true, &Plain));
        assert_eq!((level(&store, near), level(&store, far)), (0, 30));
        assert_eq!(store.update.changed, [near, far].into());
        assert!(store.give(AT, 5, None, &Plain));
        assert_eq!(level(&store, near), 5);
    }

    #[test]
    fn a_tick_tells_what_changed_since_the_last_one() {
        let mut store = empty();
        let kept = store.add(8, NodeType::Normal, AT);
        let gone = store.add(8, NodeType::Normal, [90.0, 1.0, 2.0]);
        store.delete(gone);
        let update = store.tick(1, &Plain).unwrap().update;
        assert_eq!(update.changed, [kept].into());
        assert_eq!(update.deleted, [gone]);
        assert_eq!(store.tick(2, &Plain), Some(Ticked::default()));
    }

    #[test]
    fn nothing_happens_while_the_time_stands_still() {
        let mut store = empty();
        let key = store.add(8, NodeType::Normal, AT);
        store.change(key, &NodeChange::level(-8));
        let turn = 1200 - i64::from(key);
        assert!(store.tick(turn, &Plain).is_some());
        assert_eq!(store.tick(turn, &Plain), None);
        assert_eq!(level(&store, key), 1);
    }

    /// The other part of the level that [`Plain`] is one of.
    struct West;

    impl World for West {
        fn loaded(&self, x: i32, _: i32) -> bool {
            x < 0
        }
        fn biome(&self, _: [f64; 3]) -> Aspect {
            Aspect::Unknown
        }
    }

    #[test]
    fn each_part_of_a_level_works_its_own_nodes_once_a_game_time() {
        let mut store = empty();
        let east = store.add(8, NodeType::Normal, AT);
        // 1200 keys on, so that both regenerate at the same time.
        let mut west = east;
        while west < east + 1200 {
            west = store.add(8, NodeType::Normal, [-900.0, 1.0, 2.0]);
            if west < east + 1200 {
                store.delete(west);
            }
        }
        for key in [east, west] {
            store.change(key, &NodeChange::level(-8));
        }
        // Both regenerate at this time: once, whichever part calls and however often.
        let regen = (1..=1200)
            .find(|now| {
                let mut probe = Store::new(store.nodes.clone());
                probe.tick(*now, &Plain);
                probe.tick(*now, &West);
                level(&probe, east) > 0 && level(&probe, west) > 0
            })
            .unwrap();
        assert!(store.tick(regen, &Plain).is_some());
        assert_eq!((level(&store, east), level(&store, west)), (1, 0));
        for _ in 0..2 {
            assert_eq!(store.tick(regen, &West), None);
            assert_eq!(store.tick(regen, &Plain), None);
            assert_eq!((level(&store, east), level(&store, west)), (1, 1));
        }
        // What the later part changed goes out with the next game time.
        let update = store.tick(regen + 1, &Plain).unwrap().update;
        assert!(update.changed.contains(&west));
    }

    #[test]
    fn an_event_waits_for_the_part_that_holds_its_node() {
        let mut store = empty();
        let west = store.add(4, NodeType::Normal, [-90.0, 1.0, 2.0]);
        let east = store.add(4, NodeType::Normal, AT);
        let event = FluxEvent {
            aspect: Aspect::Fire,
            size: EventSize::Minor,
        };
        for key in [west, west, east] {
            store.events.push_back(DueEvent { key, event });
        }
        let mut next = |now, world: &dyn World| {
            let ticked = store.tick(now, world);
            ticked.and_then(|ticked| ticked.event).map(|due| due.key)
        };
        assert_eq!(next(1, &Plain), Some(east));
        // One event for the whole level in a game time.
        assert_eq!(next(1, &West), None);
        assert_eq!(next(2, &Plain), None);
        assert_eq!(next(2, &West), Some(west));
        assert_eq!(next(2, &West), None);
        assert_eq!(next(3, &West), Some(west));
    }

    #[test]
    fn events_leave_the_queue_one_a_tick_whatever_comes_of_them() {
        let mut store = empty();
        let gone = store.add(4, NodeType::Normal, AT);
        let kept = store.add(4, NodeType::Normal, [90.0, 1.0, 2.0]);
        store.delete(gone);
        let event = FluxEvent {
            aspect: Aspect::Fire,
            size: EventSize::Minor,
        };
        // The first cannot happen, and nobody pays for the second.
        for key in [gone, kept, kept] {
            store.events.push_back(DueEvent { key, event });
        }
        let due = Some(DueEvent { key: kept, event });
        let events: Vec<_> = (1..5)
            .map(|now| store.tick(now, &Plain).unwrap().event)
            .collect();
        assert_eq!(events, [None, due, due, None]);
    }

    #[test]
    fn flux_starts_events_only_in_loaded_chunks() {
        let events = |x: f64| {
            let mut store = empty();
            store.rng = XorShift64::new(7);
            let key = store.add(4, NodeType::Normal, [x, 1.0, 2.0]);
            store.change(key, &flux_of(Aspect::Evil, 100));
            (0..200_000)
                .filter(|&now| store.tick(now, &Plain).unwrap().event.is_some())
                .count()
        };
        // 10,000 updates with a chance of 20 in 2,500 each.
        assert!((50..=110).contains(&events(2.0)));
        assert_eq!(events(-20.0), 0);
    }

    #[test]
    fn spilled_flux_is_held_to_100() {
        let mut store = empty();
        let key = store.add(8, NodeType::Normal, AT);
        let spilled: AspectList = [(Aspect::Metal, 70)].into_iter().collect();
        assert_eq!(store.spill(AT, &spilled, &Plain), Some(key));
        assert_eq!(store.spill(AT, &spilled, &Plain), Some(key));
        assert_eq!(store.spill([9.0, 1.0, 2.0], &spilled, &Plain), None);
        let node = store.nodes.get(key).unwrap();
        assert_eq!(node.flux.amount(Aspect::Metal), 100);
    }

    #[test]
    fn commands_set_up_and_read_a_node() {
        let mut store = empty();
        assert_eq!(obey(&mut store, Order::Level), Err("No aura node".into()));
        let add = Order::Add {
            level: 50,
            base: 40,
            kind: NodeType::Dark,
        };
        obey(&mut store, add).unwrap();
        obey(&mut store, Order::Flux(Aspect::Fire, 9)).unwrap();
        assert_eq!(store.nearest(AT).unwrap().pos, AT);
        assert_eq!(obey(&mut store, Order::Level).unwrap(), "Level 50");
        assert_eq!(
            obey(&mut store, Order::Info).unwrap(),
            "Level 50, base 40, dark, at 2.00 1.00 2.00, fire 9"
        );
        assert!(obey(&mut store, Order::Drain(51)).is_err());
        obey(&mut store, Order::Drain(50)).unwrap();
        assert_eq!(obey(&mut store, Order::Level).unwrap(), "Level 0");
        obey(&mut store, Order::Clear).unwrap();
        assert!(store.nodes.is_empty());
    }

    #[test]
    fn a_change_answers_with_the_state_after_it() {
        let mut store = empty();
        let add = Order::Add {
            level: 50,
            base: 40,
            kind: NodeType::Pure,
        };
        let fresh = "Level 50, base 40, pure, at 2.00 1.00 2.00";
        assert_eq!(obey(&mut store, add).unwrap(), fresh);
        let drained = obey(&mut store, Order::Drain(20)).unwrap();
        assert!(drained.starts_with("Level 30, base 40"), "{drained}");
    }

    #[test]
    fn flux_answers_with_the_amount_of_the_aspect() {
        let mut store = empty();
        let read = Order::Flux(Aspect::Fire, 0);
        assert_eq!(obey(&mut store, read), Err("No aura node".into()));
        store.add(40, NodeType::Normal, AT);
        let mut flux = |aspect, amount| obey(&mut store, Order::Flux(aspect, amount)).unwrap();
        assert_eq!(flux(Aspect::Fire, 0), "fire: 0");
        assert_eq!(flux(Aspect::Fire, 3), "fire: 3");
        assert_eq!(flux(Aspect::Fire, 4), "fire: 7");
        assert_eq!(flux(Aspect::Fire, 0), "fire: 7");
        assert_eq!(flux(Aspect::Evil, 0), "evil: 0");
    }

    #[test]
    fn list_answers_the_nodes_in_range_the_nearest_first() {
        let mut store = empty();
        assert_eq!(obey(&mut store, Order::List(9)).unwrap(), "0 aura nodes");
        store.add(7, NodeType::Dark, [2.0, 1.0, 12.0]);
        store.add(8, NodeType::Normal, [2.0, 1.0, 5.0]);
        store.add(9, NodeType::Normal, [2.0, 1.0, 12.5]);
        let lines = [
            "2 aura nodes",
            "Level 8, base 8, normal, at 2.00 1.00 5.00",
            "Level 7, base 7, dark, at 2.00 1.00 12.00",
        ];
        assert_eq!(obey(&mut store, Order::List(10)).unwrap(), lines.join("\n"));
    }

    #[test]
    fn clear_removes_exactly_the_nodes_that_reach_the_position() {
        let mut store = empty();
        store.add(40, NodeType::Normal, [12.0, 1.0, 2.0]);
        let kept = store.add(40, NodeType::Normal, [13.0, 1.0, 2.0]);
        obey(&mut store, Order::Clear).unwrap();
        let left: Vec<u32> = store.nodes.iter().map(|node| node.key).collect();
        assert_eq!(left, [kept]);
    }
}
