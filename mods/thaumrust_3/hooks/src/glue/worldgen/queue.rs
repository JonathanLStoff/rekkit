//! What a new chunk gets once it is in the world (`ThaumcraftWorldGenerator#generateSurface`,
//! `#generateNether`): the sites and the aura nodes, which world generation cannot make because it has no host.
//!
//! `chunk_load` marks a new chunk as pending, in an attachment that is saved with the chunk. The level's tick
//! works off the pending chunks in the world, a few at a time, each as soon as the chunks its sites reach into
//! are there. A chunk that leaves first keeps its mark and is queued again when it comes back, also after a
//! restart; a done one never is.
//!
//! The steps are `mound::step` or `hilltop::step`, `nodes::structure_step` and `nodes::random_step`. Each has its
//! own generator, so that a change in one leaves the others as they are. The trees grow with the chunk, and so do
//! the ores, but in a flat world `regen::new_chunk` makes those last.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_core::util::XorShift64;

use super::marks::{self, Arrived, Left};
use super::{hilltop, mound, nodes, regen};

/// The most chunks worked off in a tick of a level.
const PER_TICK: usize = 4;
/// The chunks that must be loaded, from the new one on each axis. A site starts anywhere in its chunk and a
/// mound is 18 blocks wide towards south-east, so it can end two chunks on.
const REACH: std::ops::RangeInclusive<i32> = -1..=2;

/// Whether a chunk's steps have run. A chunk without it was made before the mod came.
static DONE: AttachmentType<bool> = AttachmentType {
    namespace: "thaumrust_3",
    name: "sites_done",
    default: || false,
    codec: Some(AttachmentCodec {
        encode: |done| Ok([("done".into(), Tag::Byte(i8::from(*done)))].into()),
        decode: |saved| match saved.get(&"done".into()) {
            Some(Tag::Byte(done)) => Ok(*done != 0),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// The pending chunks in the world, of every level, oldest first.
static QUEUE: Mutex<Queue> = Mutex::new(Queue(Vec::new()));
static LEFT: Left = Left::new();

/// A new chunk, as its steps get it.
#[derive(Clone, Copy, Debug)]
pub struct NewChunk {
    pub level: LevelRef,
    /// `[x, z]`, in chunks.
    pub chunk: [i32; 2],
    /// Structures stay out of a flat world; the nodes do not.
    pub flat: bool,
    /// Whether obsidian totems may stand under its random node: not in a regenerated chunk.
    pub totems: bool,
    seed: i64,
}

/// Whose generator it is. The number is part of its seed: never change one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Site = 2,
    StructureNode,
    RandomNode,
}

impl NewChunk {
    /// A chunk that gets steps again, by regeneration or a command (`regen.rs`).
    pub fn again(host: &dyn ServerHost, level: LevelRef, chunk: [i32; 2], totems: bool) -> Self {
        NewChunk {
            level,
            chunk,
            flat: is_flat(host, level),
            totems,
            seed: level.seed(host).unwrap_or(0),
        }
    }

    fn rng(&self, dimension: &str, step: Step) -> XorShift64 {
        step_rng(self.seed, dimension, self.chunk, step)
    }
}

/// The same for a step of a chunk whenever it runs.
fn step_rng(seed: i64, dimension: &str, [x, z]: [i32; 2], step: Step) -> XorShift64 {
    let mut mixed = seed as u64;
    let place = [x as u32, z as u32, step as u32].map(u64::from);
    for part in dimension.bytes().map(u64::from).chain(place) {
        mixed = (mixed ^ part).wrapping_add(0x9e37_79b9_7f4a_7c15);
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^= mixed >> 31;
    }
    XorShift64::new(mixed)
}

/// Which steps a dimension's chunks get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Steps {
    /// All of them.
    Surface,
    /// The random node only.
    Nether,
    None,
}

fn steps_of(dimension: &str) -> Steps {
    match dimension {
        "minecraft:the_nether" => Steps::Nether,
        "minecraft:the_end" => Steps::None,
        _ => Steps::Surface,
    }
}

struct Queue(Vec<(String, [i32; 2])>);

impl Queue {
    /// A chunk came into the world with this mark. True if it must be marked as pending.
    fn loaded(&mut self, dimension: &str, chunk: [i32; 2], new: bool, done: Option<bool>) -> bool {
        let pending = match done {
            Some(done) => !done,
            None => new,
        };
        if pending {
            self.unloaded(dimension, chunk);
            self.0.push((dimension.to_string(), chunk));
        }
        pending && done.is_none()
    }

    fn unloaded(&mut self, dimension: &str, chunk: [i32; 2]) {
        self.0.retain(|(at, one)| at != dimension || *one != chunk);
    }

    /// Takes the next chunks of a dimension whose surroundings `is_loaded`.
    fn take(&mut self, dimension: &str, is_loaded: impl Fn([i32; 2]) -> bool) -> Vec<[i32; 2]> {
        self.0
            .extract_if(.., |(at, chunk)| {
                at == dimension && surroundings(*chunk).all(&is_loaded)
            })
            .take(PER_TICK)
            .map(|(_, chunk)| chunk)
            .collect()
    }
}

fn surroundings([x, z]: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    REACH.flat_map(move |dx| REACH.map(move |dz| [x + dx, z + dz]))
}

fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar) {}

/// `chunk_load`.
pub fn chunk_loaded(host: &mut dyn ServerHost, event: &ChunkLoadEvent<'_>) {
    if steps_of(event.dimension) == Steps::None {
        return;
    }
    let holder = Holder::Chunk(event.chunk);
    let read = DONE.get_existing(host, holder);
    let Arrived { new, mark } = match LEFT.arrived(event.dimension, event.chunk, event.new, read) {
        Ok(Some(arrived)) => arrived,
        Ok(None) => return,
        Err(error) => {
            log::error!(
                "the mark of chunk {:?} was not read: {error:?}",
                event.chunk
            );
            return;
        }
    };
    let unmarked = queue().loaded(event.dimension, event.chunk, new, mark);
    if unmarked && let Err(error) = DONE.set(host, holder, false) {
        LEFT.remember(event.dimension, event.chunk);
        if !marks::is_gone(&error) {
            log::error!("the new chunk {:?} was not marked: {error:?}", event.chunk);
        }
    }
}

/// `chunk_unload`: the chunk's mark brings it back.
pub fn chunk_unloaded(event: &ChunkUnloadEvent<'_>) {
    queue().unloaded(event.dimension, event.chunk);
}

/// `server_stopped`.
pub fn stopped() {
    queue().0.clear();
    LEFT.clear();
}

/// `level_tick_post` on a server.
pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    if queue().0.is_empty() {
        return;
    }
    let Some(level) = host.level(dimension) else {
        return;
    };
    let ready = queue().take(dimension, |[x, z]| {
        level.is_loaded(host, [x * 16, 64, z * 16])
    });
    if ready.is_empty() {
        return;
    }
    let flat = is_flat(host, level);
    let seed = level.seed(host).unwrap_or(0);
    for chunk in ready {
        // Marked first: a step that fails must not run again and again.
        if let Err(error) = DONE.set(host, Holder::Chunk(chunk), true) {
            // One that is gone still has its old mark and is queued again when it comes back.
            if !marks::is_gone(&error) {
                log::error!("chunk {chunk:?} gets no sites, it was not marked: {error:?}");
            }
            continue;
        }
        let new = NewChunk {
            level,
            chunk,
            flat,
            totems: true,
            seed,
        };
        run(steps_of(dimension), flat, |step| {
            let rng = &mut new.rng(dimension, step);
            match step {
                Step::Site => site(host, &new, rng),
                Step::StructureNode => nodes::structure_step(host, &new, rng),
                Step::RandomNode => nodes::random_step(host, &new, rng),
            }
        });
        regen::new_chunk(host, dimension, &new);
    }
}

pub fn is_flat(host: &dyn ServerHost, level: LevelRef) -> bool {
    let generator = level.generator_type(host);
    generator.is_some_and(|id| id.to_string() == FLAT_GENERATOR)
}

/// A mound or hilltop stones; not for a flat world. True if it made a node.
pub fn site(host: &mut dyn ServerHost, new: &NewChunk, rng: &mut XorShift64) -> bool {
    let [x, z] = new.chunk.map(|c| c * 16);
    let column = [x + rng.below(16) as i32, z + rng.below(16) as i32];
    if mound::is_chosen(host, new, column) {
        mound::step(host, new, column, rng)
    } else {
        hilltop::step(host, new, column, rng)
    }
}

/// Runs a chunk's steps in the original's order; `step` says whether it made a node. The random node is only
/// for a chunk that got none from a site or a structure; a silverwood's node, made elsewhere, does not count.
fn run(steps: Steps, flat: bool, mut step: impl FnMut(Step) -> bool) {
    let mut has_node = false;
    if steps == Steps::Surface {
        if !flat {
            has_node = step(Step::Site);
        }
        has_node |= step(Step::StructureNode);
    }
    if steps != Steps::None && !has_node {
        step(Step::RandomNode);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    const OVERWORLD: &str = "minecraft:overworld";

    /// A level: the saved marks, the chunks in the world, and how often each chunk's test step ran.
    struct World {
        queue: Queue,
        marks: HashMap<[i32; 2], bool>,
        loaded: HashSet<[i32; 2]>,
        runs: HashMap<[i32; 2], u32>,
    }

    impl World {
        fn new() -> Self {
            World {
                queue: Queue(Vec::new()),
                marks: HashMap::new(),
                loaded: HashSet::new(),
                runs: HashMap::new(),
            }
        }

        fn load(&mut self, chunk: [i32; 2], new: bool) {
            self.loaded.insert(chunk);
            let mark = self.marks.get(&chunk).copied();
            if self.queue.loaded(OVERWORLD, chunk, new, mark) {
                self.marks.insert(chunk, false);
            }
        }

        fn unload(&mut self, chunk: [i32; 2]) {
            self.loaded.remove(&chunk);
            self.queue.unloaded(OVERWORLD, chunk);
        }

        /// Only the marks are saved, through their codec.
        fn restart(&mut self) {
            let codec = DONE.codec.as_ref().unwrap();
            for mark in self.marks.values_mut() {
                *mark = (codec.decode)(&(codec.encode)(mark).unwrap()).unwrap();
            }
            self.queue.0.clear();
            self.loaded.clear();
        }

        fn tick(&mut self) -> usize {
            let ready = self
                .queue
                .take(OVERWORLD, |chunk| self.loaded.contains(&chunk));
            for chunk in &ready {
                self.marks.insert(*chunk, true);
                *self.runs.entry(*chunk).or_default() += 1;
            }
            ready.len()
        }
    }

    fn square(size: i32) -> impl Iterator<Item = [i32; 2]> {
        (0..size).flat_map(move |x| (0..size).map(move |z| [x, z]))
    }

    #[test]
    fn a_step_runs_once_for_each_new_chunk_also_across_a_restart() {
        let mut world = World::new();
        square(9).for_each(|chunk| world.load(chunk, true));
        // Some are done, the others wait in the save.
        assert_eq!(world.tick(), PER_TICK);
        assert_eq!(world.tick(), PER_TICK);
        world.restart();
        assert_eq!(world.tick(), 0);
        square(9).for_each(|chunk| world.load(chunk, false));
        while world.tick() > 0 {}
        // Those with all chunks from -1 to 2 around them.
        assert_eq!(world.runs.len(), 36);
        // The rim gets its turn when the chunks beyond it are made.
        for chunk in (-3..13).flat_map(|x| (-3..13).map(move |z| [x, z])) {
            if !world.loaded.contains(&chunk) {
                world.load(chunk, true);
            }
        }
        while world.tick() > 0 {}
        assert!(square(9).all(|chunk| world.runs[&chunk] == 1));
        assert!(world.runs.values().all(|runs| *runs == 1));
        // Nothing runs again, whatever the engine says of the chunk.
        world.restart();
        square(9).for_each(|chunk| world.load(chunk, chunk[0] % 2 == 0));
        assert_eq!(world.tick(), 0);
    }

    #[test]
    fn a_chunk_that_leaves_waits_for_its_return() {
        let mut world = World::new();
        square(4).for_each(|chunk| world.load(chunk, true));
        world.unload([1, 1]);
        assert_eq!(world.tick(), 0);
        world.load([1, 1], false);
        assert_eq!(world.tick(), 1);
        assert_eq!(world.runs, HashMap::from([([1, 1], 1)]));
    }

    #[test]
    fn chunks_from_before_the_mod_get_nothing() {
        let mut world = World::new();
        square(6).for_each(|chunk| world.load(chunk, false));
        assert_eq!(world.tick(), 0);
        assert!(world.marks.is_empty());
    }

    #[test]
    fn a_level_only_takes_its_own_chunks() {
        let mut queue = Queue(Vec::new());
        assert!(queue.loaded(OVERWORLD, [0, 0], true, None));
        assert!(queue.loaded("minecraft:the_nether", [0, 0], true, None));
        assert_eq!(queue.take("minecraft:the_nether", |_| true), [[0, 0]]);
        assert_eq!(queue.0, [(OVERWORLD.to_string(), [0, 0])]);
    }

    /// The steps that run when those in `nodes` make a node.
    fn order(dimension: &str, flat: bool, nodes: &[Step]) -> Vec<Step> {
        let mut ran = Vec::new();
        run(steps_of(dimension), flat, |step| {
            ran.push(step);
            nodes.contains(&step)
        });
        ran
    }

    #[test]
    fn the_steps_keep_the_originals_order_and_conditions() {
        use Step::*;
        let all = [Site, StructureNode, RandomNode];
        assert_eq!(order(OVERWORLD, false, &[]), all);
        assert_eq!(order("othermod:moon", false, &[]), all);
        // Only a site's and a structure's node keep the random one away.
        assert_eq!(order(OVERWORLD, false, &[Site]), all[..2]);
        assert_eq!(order(OVERWORLD, false, &[StructureNode]), all[..2]);
        // L4: structures stay out of flat worlds.
        assert_eq!(order(OVERWORLD, true, &[]), all[1..]);
        assert_eq!(order("minecraft:the_nether", false, &[]), all[2..]);
        assert_eq!(order("minecraft:the_end", false, &[]), []);
    }

    #[test]
    fn each_step_of_each_chunk_has_its_own_repeatable_generator() {
        let first =
            |seed, dimension, chunk, step| step_rng(seed, dimension, chunk, step).next_u64();
        let mut seen = HashSet::new();
        for seed in [0, 42] {
            for dimension in [OVERWORLD, "minecraft:the_nether"] {
                for chunk in [[0, 0], [0, 1], [1, 0], [-1, 0], [0, -1]] {
                    for step in [Step::Site, Step::StructureNode, Step::RandomNode] {
                        let number = first(seed, dimension, chunk, step);
                        assert_eq!(number, first(seed, dimension, chunk, step));
                        assert!(seen.insert(number));
                    }
                }
            }
        }
        // Neighbouring chunks roll evenly: one in 23 has a node.
        let hits = (0..230)
            .flat_map(|x| (0..100).map(move |z| [x, z]))
            .filter(|chunk| step_rng(7, OVERWORLD, *chunk, Step::RandomNode).one_in(23))
            .count();
        assert!((850..1150).contains(&hits), "{hits}");
    }
}
