use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

use ex::blocks::{lava, unstable};
use mod_api::*;
use rekkit_hooks::game;

use crate::ages;
use crate::entities::falling_block;
use crate::items::decay_block;

const QUEUE_CAP: usize = 4096;
const DRAIN_PER_TICK: usize = 256;
const AIR: &str = "minecraft:air";

#[derive(Clone, Copy)]
enum Step {
    Decay(u8),
    Fall,
}

struct Job {
    pos: [i32; 3],
    from: String,
    step: Step,
}

static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());

fn push(pos: [i32; 3], from: String, step: Step) {
    let Ok(mut queue) = QUEUE.lock() else {
        return;
    };
    if queue.len() < QUEUE_CAP {
        queue.push_back(Job { pos, from, step });
    }
}

fn roll(level: &mut dyn LevelWriteHost, bound: i32) -> i32 {
    let Some(mut random) = level.random() else {
        return -1;
    };
    let value = random.next_int_bound(bound).unwrap_or(0);
    level.set_random(random);
    value
}

fn coords(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn id(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> String {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
        .unwrap_or_default()
        .to_owned()
}

fn meta(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> u8 {
    level
        .block_state(pos)
        .and_then(|state| level.state_property(state, "kind"))
        .and_then(|kind| kind.parse().ok())
        .unwrap_or(0)
}

fn put(level: &mut dyn LevelWriteHost, pos: [i32; 3], block: &str, kind: Option<u8>) {
    let Some(mut state) = level.block_state_id(block) else {
        return;
    };
    if let Some(kind) = kind {
        state = level
            .state_with_property(state, "kind", &kind.to_string())
            .unwrap_or(state);
    }
    level.set_block(
        pos,
        state,
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
    );
}

fn neighbour(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> unstable::Neighbour {
    let name = id(level, pos);
    let air = name.is_empty() || name == "minecraft:air";
    let decay = name == unstable::DECAY_BLOCK;
    let state = level.block_state(pos);
    let hardness = state
        .and_then(|state| level.block_states().destroy_speed(state))
        .unwrap_or(-1.0);
    let blast = state
        .and_then(|state| level.block_states().explosion_resistance(state))
        .unwrap_or(0.0);
    let tile = state
        .and_then(|state| level.block_states().has_block_entity(state))
        .unwrap_or(false);
    let replaceable = state
        .and_then(|state| level.block_states().replaceable(state))
        .unwrap_or(false);
    let solid = !air && !decay && hardness >= 0.0;
    unstable::Neighbour {
        air,
        decay,
        solid,
        tile,
        replaceable,
        hardness: if air { 0.0 } else { hardness },
        blast: if air { 0.0 } else { blast },
    }
}

fn black_sides(level: &mut dyn LevelWriteHost, pos: [i32; 3]) {
    for step in unstable::SIX.iter().take(4) {
        let at = [pos[0] + step[0], pos[1], pos[2] + step[2]];
        let view = neighbour(level, at);
        if !view.air && view.convertible() {
            let from = id(level, at);
            push(at, from, Step::Decay(0));
        }
    }
}

struct Decay {
    block: BlockKey,
}

fn act(level: &mut dyn LevelWriteHost, pos: [i32; 3]) {
    let kind = meta(level, pos);
    if kind == 0 {
        if roll(level, unstable::BLACK_DECAY_ROLL as i32) == 0 {
            black_sides(level, pos);
            let below = [pos[0], pos[1] - 1, pos[2]];
            let view = neighbour(level, below);
            if view.clearable() {
                let from = id(level, below);
                push(below, from, Step::Fall);
            }
        } else if roll(level, unstable::BLACK_CORRUPT_ROLL as i32) == 0 {
            black_sides(level, pos);
        }
        return;
    }
    for step in unstable::SIX {
        let at = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
        let view = neighbour(level, at);
        if !view.convertible() || (view.decay && meta(level, at) == kind) {
            continue;
        }
        let Some(difficulty) = unstable::spread_difficulty(kind, view) else {
            continue;
        };
        if roll(level, difficulty as i32) == 0 {
            let from = id(level, at);
            push(at, from, Step::Decay(kind));
        }
    }
}

impl Decay {
    fn schedule(&self, level: &mut dyn LevelWriteHost, pos: [i32; 3]) {
        level.schedule_block_tick(pos, self.block, unstable::TICK_RATE as i32);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Decay {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        self.schedule(level, coords(event.pos));
        Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = coords(event.pos);
        act(level, pos);
        self.schedule(level, pos);
        Flow::Cancel
    }

    fn destroy_progress(
        &self,
        host: HostSide<'_>,
        event: &mut DestroyProgressEvent,
    ) -> Option<f32> {
        let metadata = match &host {
            HostSide::Server(host) => host.block_states(),
            HostSide::Client(host) => host.block_states(),
        };
        let kind = event
            .state
            .property(&metadata, "kind")
            .ok()
            .flatten()
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(0);
        let hardness = unstable::handler(kind).hardness;
        Some(event.vanilla * 0.5 / hardness)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let level = host.level(event.dimension.key().id())?;
        let state = level.block_state(host, coords(event.pos))?;
        let name = host.block_state_string(state)?;
        let kind = name
            .split("kind=")
            .nth(1)
            .and_then(|rest| rest.split([',', ']']).next())
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        let key = host.item_key(&Identifier::parse(decay_block::ID).ok()?)?;
        let mut stack = ItemStack::of(key);
        decay_block::with_kind(&mut stack, kind);
        Some(stack)
    }
}

struct Flowing;

fn is_flowing(name: &str, level: Option<&str>) -> bool {
    name == lava::FLOWING || (name == lava::STILL && level.is_some_and(|value| value != "0"))
}

fn flowing_here(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> bool {
    let name = id(level, pos);
    let value = level
        .block_state(pos)
        .and_then(|state| level.state_property(state, "level"))
        .map(|value| value.to_string());
    is_flowing(&name, value.as_deref())
}

#[mod_api::horizon_part]
impl BlockPart for Flowing {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let pos = coords(event.pos);
        if flowing_here(level, pos)
            && lava::turns_to_basalt(roll(level, lava::BASALT_ROLL as i32) as u32)
        {
            put(level, pos, lava::BASALT, None);
        }
        Flow::Continue
    }
}

fn bare_name(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let name = host.block_state_string(state)?;
    Some(name.split('[').next().unwrap_or_default().to_owned())
}

fn candidate_levels(host: &dyn ServerHost) -> Vec<LevelRef> {
    std::iter::once("minecraft:overworld".to_owned())
        .chain((0..ages::AGES).map(ages::dimension))
        .filter_map(|dimension| host.level(&dimension))
        .collect()
}

fn run(host: &mut dyn ServerHost, levels: &[LevelRef], job: Job) {
    let found = levels
        .iter()
        .copied()
        .find(|level| bare_name(&*host, *level, job.pos).as_deref() == Some(job.from.as_str()));
    let Some(level) = found else {
        return;
    };
    if host.block_entity(level, job.pos).is_some() {
        return;
    }
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    match job.step {
        Step::Decay(kind) => {
            let named = format!("{}[kind={kind}]", unstable::DECAY_BLOCK);
            let Some(state) = host
                .block_state_id(&named)
                .or_else(|| host.block_state_id(unstable::DECAY_BLOCK))
            else {
                return;
            };
            let _ = level.set_block(host, job.pos, state, flags);
        }
        Step::Fall => {
            let Some(air) = host.block_state_id(AIR) else {
                return;
            };
            let _ = level.set_block(host, job.pos, air, flags);
            let [x, y, z] = job.pos;
            let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
            falling_block::spawn(host, level, at, &job.from);
        }
    }
}

pub fn drain(host: &mut dyn ServerHost) {
    let jobs: Vec<Job> = {
        let Ok(mut queue) = QUEUE.lock() else {
            return;
        };
        let take = queue.len().min(DRAIN_PER_TICK);
        queue.drain(..take).collect()
    };
    if jobs.is_empty() {
        return;
    }
    let levels = candidate_levels(&*host);
    for job in jobs {
        run(host, &levels, job);
    }
}

const SAMPLES_PER_PLAYER: u32 = 3;
const SAMPLE_BOX: u64 = 16;
static SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

fn sample(bound: u64) -> u64 {
    game::sample(&SEED, bound)
}

fn offset() -> i32 {
    sample(SAMPLE_BOX) as i32 - (SAMPLE_BOX as i32 / 2)
}

fn flowing_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let Some(name) = host.block_state_string(state) else {
        return false;
    };
    let bare = name.split('[').next().unwrap_or_default();
    let value = name
        .split("level=")
        .nth(1)
        .and_then(|rest| rest.split([',', ']']).next());
    is_flowing(bare, value)
}

pub fn sample_flowing(host: &mut dyn ServerHost) {
    let players = host.players().server_players();
    for player in players {
        let entity = player.entity();
        let (Some(level), Some(feet)) = (entity.level(&*host), entity.position(&*host)) else {
            continue;
        };
        let center = feet.map(|at| at.floor() as i32);
        for _ in 0..SAMPLES_PER_PLAYER {
            let pos = [
                center[0] + offset(),
                center[1] + offset(),
                center[2] + offset(),
            ];
            if !flowing_at(&*host, level, pos)
                || !lava::turns_to_basalt(sample(u64::from(lava::BASALT_ROLL)) as u32)
            {
                continue;
            }
            let Some(basalt) = host.block_state_id(lava::BASALT) else {
                continue;
            };
            let _ = level.set_block(
                host,
                pos,
                basalt,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
    }
}

pub fn stopped() {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.clear();
    }
}

const LECTERN: &str = "mystcraft:lectern";

struct Lectern;

#[mod_api::horizon_part]
impl BlockPart for Lectern {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
        let facing = ["north", "east", "south", "west"][quarter as usize];
        event.state.with(&states, "facing", facing).ok().map(Some)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let lectern = registrar.block_key(LECTERN);
    registrar.block_part(lectern, Lectern);
    let decay = registrar.block_key(unstable::DECAY_BLOCK);
    registrar.block_part(decay, Decay { block: decay });
    let flowing = registrar.block_key(lava::FLOWING);
    registrar.block_part(flowing, Flowing);
    let still = registrar.block_key(lava::STILL);
    registrar.block_part(still, Flowing);
}
