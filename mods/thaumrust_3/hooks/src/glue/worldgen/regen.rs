//! Regeneration of old chunks (`EventHandler:176-191`, `WorldTicker:44-70`, `ThaumcraftWorldGenerator`), and the
//! operator command `generate`, which runs one step of it on one chunk.
//!
//! Each chunk carries the `regen_key` it was last generated under. One that is loaded with another key, or none,
//! is queued when a switch is on, and the level's tick runs the steps switched on, from the chunk's own seed. It
//! keeps its old mark until then, so one that leaves first is queued again when it comes back.
//!
//! The sites and nodes are the steps of `queue.rs`. Trees, flowers and ores are engine features: where they go
//! is rolled here, what they roll inside themselves uses the level's random.

use std::ops::RangeInclusive;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::MOD_ID;
use tc::config::Config;
use tc::worldgen::biomes::trees_generate;
use tc::worldgen::flat::{OreSource, ore_source};
use tc::worldgen::tree_shape::{ChunkTree, chunk_tree};

use super::marks::{self, Arrived, Left};
use super::nodes;
use super::queue::{self, NewChunk};
use crate::glue::config;

/// The most chunks worked off in a tick of a level.
const PER_TICK: usize = 10;
/// A biome with trees: the roll comes before the place, whose biome is asked after it.
const WOODED: &str = "minecraft:plains";
/// The biome of the cinderpearl, as in its biome modifier, and one chunk of it in how many has a patch.
const CINDERPEARL_BIOME: &str = "minecraft:desert";
const CINDERPEARL_ODDS: u64 = 30;
const ORE_TRIES: usize = 15;
const VEIN_TRIES: usize = 8;
const COMMAND: &str = "generate <x:integer> <z:integer> <step:word>";

/// The key a chunk was last generated under. A chunk without it was made before the mod came.
static KEY: AttachmentType<String> = AttachmentType {
    namespace: "thaumrust_3",
    name: "regen_key",
    default: String::new,
    codec: Some(AttachmentCodec {
        encode: |key| Ok([("key".into(), Tag::String(key.as_str().into()))].into()),
        decode: |saved| match saved.get(&"key".into()) {
            Some(Tag::String(key)) => key.to_string().map_err(|_| AttachmentError::Decode),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// The chunks to regenerate, of every level, oldest first.
static QUEUE: Mutex<Queue<()>> = Mutex::new(Queue(Vec::new()));
static LEFT: Left = Left::new();
/// The steps that commands asked for.
static ORDERS: Mutex<Queue<Step>> = Mutex::new(Queue(Vec::new()));

/// A step of `generateSurface`, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Trees = 1,
    Structures,
    Aura,
    Cinnabar,
    Amber,
    Infused,
}

impl Step {
    const ALL: [Step; 6] = [
        Step::Trees,
        Step::Structures,
        Step::Aura,
        Step::Cinnabar,
        Step::Amber,
        Step::Infused,
    ];

    /// Its name in the command.
    fn name(self) -> &'static str {
        match self {
            Step::Trees => "trees",
            Step::Structures => "structures",
            Step::Aura => "aura",
            Step::Cinnabar => "cinnabar",
            Step::Amber => "amber",
            Step::Infused => "infused",
        }
    }

    fn is_on(self, config: &Config) -> bool {
        match self {
            Step::Trees => config.regen_trees,
            Step::Structures => config.regen_structures,
            Step::Aura => config.regen_aura_nodes,
            Step::Cinnabar => config.regen_cinnibar_ore,
            Step::Amber => config.regen_amber_ore,
            Step::Infused => config.regen_infused_stone,
        }
    }

    /// Whether a dimension's chunks get it at all.
    fn runs_in(self, dimension: &str, flat: bool) -> bool {
        match dimension {
            "minecraft:the_nether" => self == Step::Aura,
            "minecraft:the_end" => false,
            _ => !(flat && matches!(self, Step::Trees | Step::Structures)),
        }
    }

    /// The chunks that must be loaded, from its own on each axis. The engine places a feature only with the
    /// eight chunks around it; a mound can end two chunks on.
    fn reach(self) -> RangeInclusive<i32> {
        match self {
            Step::Structures => -1..=2,
            _ => -1..=1,
        }
    }

    fn has_room(self, [x, z]: [i32; 2], is_loaded: impl Fn([i32; 2]) -> bool) -> bool {
        self.reach()
            .all(|dx| self.reach().all(|dz| is_loaded([x + dx, z + dz])))
    }
}

/// The steps switched on.
fn switched_on(config: &Config) -> Vec<Step> {
    let on = |step: &Step| step.is_on(config);
    Step::ALL.into_iter().filter(on).collect()
}

/// What a chunk that comes into the world needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrival {
    Nothing,
    /// The current key. The original marks every chunk it saves, so with every switch off too.
    Mark,
    Regenerate,
}

fn arrival(new: bool, mark: Option<&str>, config: &Config) -> Arrival {
    if mark == Some(config.regen_key.as_str()) {
        Arrival::Nothing
    } else if new || switched_on(config).is_empty() {
        Arrival::Mark
    } else {
        Arrival::Regenerate
    }
}

/// Chunks by dimension, each with what is to be done there.
struct Queue<T>(Vec<(String, [i32; 2], T)>);

impl<T> Queue<T> {
    fn push(&mut self, dimension: &str, chunk: [i32; 2], what: T) {
        self.0.push((dimension.to_string(), chunk, what));
    }

    fn remove(&mut self, dimension: &str, chunk: [i32; 2]) {
        self.0
            .retain(|(at, one, _)| at != dimension || *one != chunk);
    }

    /// Takes the next chunks of a dimension that are `ready`.
    fn take(&mut self, dimension: &str, ready: impl Fn([i32; 2]) -> bool) -> Vec<([i32; 2], T)> {
        self.take_for(dimension, |chunk, _| ready(chunk))
    }

    /// [`Self::take`], where it also depends on what is to be done.
    fn take_for(
        &mut self,
        dimension: &str,
        ready: impl Fn([i32; 2], &T) -> bool,
    ) -> Vec<([i32; 2], T)> {
        self.0
            .extract_if(.., |(at, chunk, what)| {
                at == dimension && ready(*chunk, what)
            })
            .take(PER_TICK)
            .map(|(_, chunk, what)| (chunk, what))
            .collect()
    }
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `chunk_load`.
pub fn chunk_loaded(host: &mut dyn ServerHost, event: &ChunkLoadEvent<'_>) {
    let holder = Holder::Chunk(event.chunk);
    let read = KEY.get_existing(host, holder);
    let Arrived { new, mark } = match LEFT.arrived(event.dimension, event.chunk, event.new, read) {
        Ok(Some(arrived)) => arrived,
        Ok(None) => return,
        Err(error) => {
            log::error!(
                "the regen_key of chunk {:?} was not read: {error:?}",
                event.chunk
            );
            return;
        }
    };
    let config = config::current(host.config_files());
    match arrival(new, mark.as_deref(), config) {
        Arrival::Nothing => {}
        Arrival::Mark => {
            if !set_mark(host, event.chunk, config) && new {
                LEFT.remember(event.dimension, event.chunk);
            }
        }
        Arrival::Regenerate => {
            let mut queue = lock(&QUEUE);
            queue.remove(event.dimension, event.chunk);
            queue.push(event.dimension, event.chunk, ());
        }
    }
}

/// True if it is marked.
fn set_mark(host: &mut dyn ServerHost, chunk: [i32; 2], config: &Config) -> bool {
    match KEY.set(host, Holder::Chunk(chunk), config.regen_key.clone()) {
        Ok(_) => true,
        Err(error) => {
            // One that is gone is asked again when it comes back.
            if !marks::is_gone(&error) {
                log::error!("chunk {chunk:?} was not marked with the regen_key: {error:?}");
            }
            false
        }
    }
}

/// `chunk_unload`: its old mark brings the chunk back.
pub fn chunk_unloaded(event: &ChunkUnloadEvent<'_>) {
    lock(&QUEUE).remove(event.dimension, event.chunk);
    let orders = lock(&ORDERS).take(event.dimension, |chunk| chunk == event.chunk);
    for (chunk, step) in orders {
        log::warn!("chunk {chunk:?} left before its {} came", step.name());
    }
}

/// `server_stopped`.
pub fn stopped() {
    lock(&QUEUE).0.clear();
    LEFT.clear();
    lock(&ORDERS).0.clear();
}

/// `level_tick_post` on a server.
pub fn tick(host: &mut dyn ServerHost) {
    if lock(&QUEUE).0.is_empty() && lock(&ORDERS).0.is_empty() {
        return;
    }
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    // One whose chunks another part of the level holds waits for that part's tick.
    let orders = lock(&ORDERS).take_for(dimension, |chunk, step| {
        step.has_room(chunk, |chunk| is_loaded(host, level, chunk))
    });
    for (chunk, step) in orders {
        let new = NewChunk::again(host, level, chunk, true);
        run(host, dimension, &new, &[step]);
    }

    let config = config::current(host.config_files());
    let steps = switched_on(config);
    let ready = lock(&QUEUE).take(dimension, |chunk| {
        let fits = |step: &Step| step.has_room(chunk, |chunk| is_loaded(host, level, chunk));
        steps.iter().all(fits)
    });
    for (chunk, ()) in ready {
        // Marked first: a step that fails must not run again and again.
        if set_mark(host, chunk, config) {
            let new = NewChunk::again(host, level, chunk, false);
            run(host, dimension, &new, &steps);
        }
    }
}

fn is_loaded(host: &dyn ServerHost, level: LevelRef, [x, z]: [i32; 2]) -> bool {
    level.is_loaded(host, [x * 16, 64, z * 16])
}

/// The first two `nextLong` of a `java.util.Random`.
fn java_longs(seed: i64) -> [i64; 2] {
    const MULTIPLIER: u64 = 0x5_DEEC_E66D;
    const MASK: u64 = (1 << 48) - 1;
    let mut state = (seed as u64 ^ MULTIPLIER) & MASK;
    let mut next = || {
        state = state.wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        i64::from((state >> 16) as i32)
    };
    std::array::from_fn(|_| (next() << 32).wrapping_add(next()))
}

/// The seed of a chunk's world generation (`WorldTicker:55-59`).
fn chunk_seed(world: i64, [x, z]: [i32; 2]) -> i64 {
    let [for_x, for_z] = java_longs(world).map(|long| long >> 3);
    for_x
        .wrapping_mul(x.into())
        .wrapping_add(for_z.wrapping_mul(z.into()))
        ^ world
}

/// A step has its own generator, so that what it makes does not depend on the other switches.
fn step_rng(world: i64, chunk: [i32; 2], step: Step) -> XorShift64 {
    let own = (step as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut mixed = (chunk_seed(world, chunk) as u64).wrapping_add(own);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    XorShift64::new(mixed ^ (mixed >> 31))
}

/// The steps that a new chunk gets here and not from its features.
fn native_steps(flat: bool) -> &'static [Step] {
    match ore_source(flat) {
        OreSource::Native => &[Step::Cinnabar, Step::Amber, Step::Infused],
        OreSource::Features => &[],
    }
}

/// The ores of a new chunk of a flat world.
pub fn new_chunk(host: &mut dyn ServerHost, dimension: &str, new: &NewChunk) {
    run(host, dimension, new, native_steps(new.flat));
}

/// Runs those of the steps that the dimension has.
fn run(host: &mut dyn ServerHost, dimension: &str, new: &NewChunk, steps: &[Step]) {
    let seed = new.level.seed(host).unwrap_or(0);
    // A node of a site or a structure keeps the random one away.
    let mut has_node = false;
    for step in steps {
        if !step.runs_in(dimension, new.flat) {
            continue;
        }
        let rng = &mut step_rng(seed, new.chunk, *step);
        match step {
            Step::Trees => trees(host, new, rng),
            Step::Structures => has_node = queue::site(host, new, rng),
            Step::Aura => {
                if dimension != "minecraft:the_nether" {
                    has_node |= nodes::structure_step(host, new, rng);
                }
                if !has_node {
                    nodes::random_step(host, new, rng);
                }
            }
            Step::Cinnabar | Step::Amber | Step::Infused => ores(host, new, *step, rng),
        }
    }
}

/// A column of the chunk, `[x, z]` in blocks.
fn column(rng: &mut XorShift64, chunk: [i32; 2]) -> [i32; 2] {
    chunk.map(|c| c * 16 + rng.below(16) as i32)
}

/// The y over the highest block of a column that stops movement or is a fluid, leaves too.
fn surface(host: &dyn ServerHost, [x, z]: [i32; 2]) -> Option<i32> {
    let heights = host.surface_heights(host.dimension(), &[(x, z)], Heightmap::MotionBlocking);
    heights.ok()?.first().copied()?
}

/// A tree now and then, and in a desert a patch of cinderpearl.
fn trees(host: &mut dyn ServerHost, new: &NewChunk, rng: &mut XorShift64) {
    if let Some(tree) = chunk_tree(rng, new.flat, WOODED)
        && let Some((pos, biome)) = ground(host, new, rng)
        && trees_generate(&biome)
    {
        let feature = match tree {
            ChunkTree::Silverwood => "thaumrust_3:silverwood_tree",
            ChunkTree::Greatwood => "thaumrust_3:greatwood_tree",
        };
        place(host, new.level, feature, pos);
    }
    if let Some((pos, biome)) = ground(host, new, rng)
        && biome == CINDERPEARL_BIOME
        && rng.one_in(CINDERPEARL_ODDS)
    {
        let patch = "thaumrust_3:magical_flower_patches";
        place(host, new.level, patch, pos);
    }
}

/// A place on the surface of the chunk, and its biome.
fn ground(
    host: &dyn ServerHost,
    new: &NewChunk,
    rng: &mut XorShift64,
) -> Option<([i32; 3], String)> {
    let [x, z] = column(rng, new.chunk);
    let pos = [x, surface(host, [x, z])?, z];
    Some((pos, new.level.biome_at(host, pos)?))
}

fn ores(host: &mut dyn ServerHost, new: &NewChunk, step: Step, rng: &mut XorShift64) {
    let (feature, tries) = match step {
        Step::Cinnabar => ("thaumrust_3:ore_cinnabar", ORE_TRIES),
        Step::Amber => ("thaumrust_3:ore_amber", ORE_TRIES),
        _ => ("thaumrust_3:ore_infused_stone", VEIN_TRIES),
    };
    for _ in 0..tries {
        let pos = ore_try(rng, new.chunk, step, |column| surface(host, column));
        // A try under the world hits nothing; the engine would refuse it.
        if let Some(pos) = pos
            && new.level.block(host, pos).is_some()
        {
            place(host, new.level, feature, pos);
        }
    }
}

/// Where a try for an ore goes. None if its surface cannot be read.
fn ore_try(
    rng: &mut XorShift64,
    chunk: [i32; 2],
    step: Step,
    surface: impl Fn([i32; 2]) -> Option<i32>,
) -> Option<[i32; 3]> {
    let [x, z] = column(rng, chunk);
    let y = match step {
        // A fifth of the original's world height.
        Step::Cinnabar => rng.below(256 / 5) as i32,
        Step::Amber => {
            let depth = 5 + rng.below(25) as i32;
            surface([x, z])? - depth
        }
        _ => rng.below(60) as i32,
    };
    Some([x, y, z])
}

fn place(host: &mut dyn ServerHost, level: LevelRef, feature: &str, pos: [i32; 3]) {
    if let Err(refused) = level.place_feature(host, feature, pos) {
        log::error!("{feature} was not placed at {pos:?}: {refused:?}");
    }
}

/// `register_commands`.
pub fn commands(event: &mut RegisterCommandsEvent<'_>) {
    let command = Command::op(&format!("{MOD_ID} {COMMAND}"), 2);
    event.commands.push(command);
}

/// Runs a `generate` command; false if it is another one.
pub fn run_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> bool {
    let command = &event.command;
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words != [MOD_ID, "generate"] {
        return false;
    }
    let answer = order(&command.arguments).and_then(|(chunk, step)| ask(host, chunk, step));
    let told = match answer {
        Ok(line) => host.commands().feedback(Text::literal(line)),
        Err(line) => host.commands().failure(Text::literal(line)),
    };
    if let Err(error) = told {
        log::error!("a generate command was not answered: {error:?}");
    }
    true
}

/// The chunk and the step of a command, which gives a position in blocks.
fn order(arguments: &[CommandArgument]) -> Result<([i32; 2], Step), String> {
    let value = |name: &str| {
        let argument = arguments.iter().find(|argument| argument.name == name);
        argument.map(|argument| &argument.value)
    };
    let chunk = |name: &str| match value(name) {
        Some(CommandArgumentValue::Integer(block)) => Ok(block >> 4),
        _ => Err(format!("No {name}")),
    };
    let Some(CommandArgumentValue::String(word)) = value("step") else {
        return Err("No step".into());
    };
    let step = Step::ALL.into_iter().find(|step| step.name() == word);
    let step = step.ok_or_else(|| {
        let names = Step::ALL.map(Step::name).join(", ");
        format!("No step {word}: {names}")
    })?;
    Ok(([chunk("x")?, chunk("z")?], step))
}

/// Leaves the step to the next tick of the level, as only a ticking level can be generated in.
fn ask(host: &mut dyn ServerHost, chunk: [i32; 2], step: Step) -> Result<String, String> {
    let dimension = host.dimension();
    let level = host.level(dimension).ok_or("The level is not loaded")?;
    let name = step.name();
    if !step.runs_in(dimension, queue::is_flat(host, level)) {
        return Err(format!("Chunks of this world get no {name}"));
    }
    if !step.has_room(chunk, |chunk| is_loaded(host, level, chunk)) {
        return Err("The chunks around it are not loaded".into());
    }
    lock(&ORDERS).push(dimension, chunk, step);
    let [x, z] = chunk;
    Ok(format!("Generating {name} in chunk {x}, {z}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    fn config(key: &str, on: &[Step]) -> Config {
        Config {
            regen_key: key.into(),
            regen_trees: on.contains(&Step::Trees),
            regen_structures: on.contains(&Step::Structures),
            regen_aura_nodes: on.contains(&Step::Aura),
            regen_cinnibar_ore: on.contains(&Step::Cinnabar),
            regen_amber_ore: on.contains(&Step::Amber),
            regen_infused_stone: on.contains(&Step::Infused),
            ..Config::default()
        }
    }

    fn steps(dimension: &str, flat: bool) -> Vec<Step> {
        let runs = |step: &Step| step.runs_in(dimension, flat);
        Step::ALL.into_iter().filter(runs).collect()
    }

    #[test]
    fn every_switch_is_off_by_default_and_turns_on_its_own_step() {
        assert_eq!(switched_on(&Config::default()), []);
        for step in Step::ALL {
            assert_eq!(switched_on(&config("a", &[step])), [step]);
        }
        assert_eq!(switched_on(&config("a", &Step::ALL)), Step::ALL);
    }

    #[test]
    fn dimensions_and_flat_worlds_leave_steps_out() {
        assert_eq!(steps(OVERWORLD, false), Step::ALL);
        assert_eq!(steps("othermod:moon", false), Step::ALL);
        assert_eq!(steps(OVERWORLD, true), Step::ALL[2..]);
        for flat in [false, true] {
            assert_eq!(steps(NETHER, flat), [Step::Aura]);
            assert_eq!(steps("minecraft:the_end", flat), []);
        }
    }

    #[test]
    fn a_new_chunk_gets_its_ores_here_in_a_flat_world_only() {
        assert_eq!(native_steps(true), &Step::ALL[3..]);
        let mut native = native_steps(true).iter();
        assert!(native.all(|step| step.runs_in(OVERWORLD, true)));
        assert!(native_steps(false).is_empty());
    }

    #[test]
    fn a_chunk_without_the_current_key_is_regenerated_when_a_switch_is_on() {
        let on = config("two", &[Step::Amber]);
        assert_eq!(arrival(false, None, &on), Arrival::Regenerate);
        assert_eq!(arrival(false, Some("one"), &on), Arrival::Regenerate);
        assert_eq!(arrival(false, Some("two"), &on), Arrival::Nothing);
        // A new one has just been generated.
        assert_eq!(arrival(true, None, &on), Arrival::Mark);

        let off = config("two", &[]);
        assert_eq!(arrival(false, None, &off), Arrival::Mark);
        assert_eq!(arrival(false, Some("one"), &off), Arrival::Mark);
        assert_eq!(arrival(false, Some("two"), &off), Arrival::Nothing);
    }

    #[test]
    fn the_mark_is_saved() {
        let codec = KEY.codec.as_ref().unwrap();
        for key in ["DEFAULT", "", "a b"] {
            let saved = (codec.encode)(&key.to_string()).unwrap();
            assert_eq!((codec.decode)(&saved).unwrap(), key);
        }
        assert!((codec.decode)(&Compound::default()).is_err());
    }

    #[test]
    fn ten_chunks_a_tick_of_each_level_oldest_first() {
        let mut queue = Queue(Vec::new());
        for x in 0..25 {
            queue.push(OVERWORLD, [x, 0], ());
        }
        queue.push(NETHER, [7, 7], ());
        let mut take = |dimension: &str, ready: fn([i32; 2]) -> bool| -> Vec<i32> {
            let taken = queue.take(dimension, ready);
            taken.into_iter().map(|([x, _], ())| x).collect()
        };
        assert_eq!(take(OVERWORLD, |_| true), Vec::from_iter(0..10));
        assert_eq!(take(NETHER, |_| true), [7]);
        // One whose surroundings are missing waits, and does not hold up the others.
        let rest: Vec<i32> = (10..21).filter(|x| *x != 12).collect();
        assert_eq!(take(OVERWORLD, |[x, _]| x != 12), rest);
        assert_eq!(take(OVERWORLD, |_| true), [12, 21, 22, 23, 24]);
        assert!(take(OVERWORLD, |_| true).is_empty());
    }

    #[test]
    fn a_chunk_that_leaves_is_taken_out_of_its_own_level_only() {
        let mut queue = Queue(Vec::new());
        queue.push(OVERWORLD, [1, 2], ());
        queue.push(NETHER, [1, 2], ());
        queue.remove(OVERWORLD, [1, 2]);
        assert!(queue.take(OVERWORLD, |_| true).is_empty());
        assert_eq!(queue.take(NETHER, |_| true), [([1, 2], ())]);
    }

    #[test]
    fn an_order_outside_the_held_chunks_stays_queued() {
        let mut orders = Queue(Vec::new());
        orders.push(OVERWORLD, [0, 0], Step::Amber);
        let mut part = |low: i32| {
            let held = move |[x, _]: [i32; 2]| x >= low;
            let taken = orders.take_for(OVERWORLD, |chunk, step| step.has_room(chunk, held));
            taken.len()
        };
        assert_eq!([part(5), part(0), part(-1), part(-1)], [0, 0, 1, 0]);
    }

    #[test]
    fn a_step_waits_for_the_chunks_it_reaches() {
        let square = |low: i32, high: i32| {
            move |chunk: [i32; 2]| chunk.iter().all(|c| (low..=high).contains(c))
        };
        assert!(Step::Amber.has_room([0, 0], square(-1, 1)));
        assert!(!Step::Amber.has_room([0, 0], square(0, 1)));
        assert!(!Step::Structures.has_room([0, 0], square(-1, 1)));
        assert!(Step::Structures.has_room([0, 0], square(-1, 2)));
    }

    #[test]
    fn a_chunks_seed_is_that_of_its_world_generation() {
        // What Java gives for `new Random(0)`.
        assert_eq!(
            java_longs(0),
            [-4_962_768_465_676_381_896, 4_437_113_781_045_784_766]
        );
        let [x, z] = java_longs(42).map(|long| long >> 3);
        assert_eq!(chunk_seed(42, [0, 0]), 42);
        assert_eq!(chunk_seed(42, [1, 0]), x ^ 42);
        assert_eq!(chunk_seed(42, [0, -1]), z.wrapping_neg() ^ 42);
        let both = x.wrapping_mul(-3).wrapping_add(z.wrapping_mul(5));
        assert_eq!(chunk_seed(42, [-3, 5]), both ^ 42);
    }

    #[test]
    fn a_step_makes_the_same_again_and_another_step_something_else() {
        let columns = |chunk, step| -> Vec<[i32; 2]> {
            let rng = &mut step_rng(42, chunk, step);
            let tries = (0..ORE_TRIES).map(|_| ore_try(rng, chunk, step, |_| Some(64)).unwrap());
            tries.map(|[x, _, z]| [x & 15, z & 15]).collect()
        };
        let amber = columns([4, -4], Step::Amber);
        assert_eq!(amber, columns([4, -4], Step::Amber));
        assert_ne!(amber, columns([5, -4], Step::Amber));
        assert_ne!(amber, columns([4, -4], Step::Cinnabar));
    }

    #[test]
    fn ores_go_to_the_originals_depths_in_their_own_chunk() {
        for (step, lowest, highest) in [
            (Step::Cinnabar, 0, 50),
            // 5 to 29 under a surface at 70.
            (Step::Amber, 41, 65),
            (Step::Infused, 0, 59),
        ] {
            let mut rng = step_rng(1, [-2, 3], step);
            let mut heights = Vec::new();
            for _ in 0..5000 {
                let [x, y, z] = ore_try(&mut rng, [-2, 3], step, |_| Some(70)).unwrap();
                assert!((-32..-16).contains(&x) && (48..64).contains(&z));
                heights.push(y);
            }
            assert_eq!(heights.iter().min(), Some(&lowest), "{step:?}");
            assert_eq!(heights.iter().max(), Some(&highest), "{step:?}");
        }
        let mut rng = step_rng(1, [0, 0], Step::Amber);
        assert_eq!(ore_try(&mut rng, [0, 0], Step::Amber, |_| None), None);
    }

    #[test]
    fn neighbouring_chunks_roll_trees_evenly() {
        let count = |wanted| {
            (0..400)
                .flat_map(|x| (0..100).map(move |z| [x, z]))
                .filter(|chunk| {
                    let rng = &mut step_rng(7, *chunk, Step::Trees);
                    chunk_tree(rng, false, WOODED) == Some(wanted)
                })
                .count()
        };
        // Of 40000: 400 and 1980.
        let silverwoods = count(ChunkTree::Silverwood);
        assert!((320..480).contains(&silverwoods), "{silverwoods}");
        let greatwoods = count(ChunkTree::Greatwood);
        assert!((1780..2180).contains(&greatwoods), "{greatwoods}");
    }

    #[test]
    fn the_command_names_a_chunk_by_blocks_and_a_step() {
        let read = |x: i32, z: i32, step: &str| {
            order(&[
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(x)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(z)),
                CommandArgument::new("step".into(), CommandArgumentValue::String(step.into())),
            ])
        };
        assert_eq!(read(67208, 16008, "amber"), Ok(([4200, 1000], Step::Amber)));
        assert_eq!(read(-1, 16, "trees"), Ok(([-1, 1], Step::Trees)));
        for step in Step::ALL {
            assert_eq!(read(0, 0, step.name()), Ok(([0, 0], step)));
        }
        assert_eq!(
            read(0, 0, "gold").unwrap_err(),
            "No step gold: trees, structures, aura, cinnabar, amber, infused"
        );
        assert_eq!(order(&[]).unwrap_err(), "No step");
    }
}
