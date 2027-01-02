use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use ex::blocks::unstable;
use ex::instability::player_status::{Audience, Status};
use ex::instability::{self, Action, Chunk, EntityEffect, SECTIONS, World};
use mod_api::*;

use crate::ages;
use crate::blocks;
use crate::commands;
use crate::entities::{lightning_bolt, meteor};
use crate::volcano;

const HEIGHT: i32 = 256;
const AIR: &str = "air";

static NAMES: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();

fn intern(name: &str) -> &'static str {
    let set = NAMES.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = set.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(found) = set.get(name) {
        return found;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    set.insert(leaked);
    leaked
}

fn short(name: &str) -> &str {
    let bare = name.split('[').next().unwrap_or(name);
    bare.strip_prefix("minecraft:").unwrap_or(bare)
}

struct Engine<'a> {
    host: &'a dyn ServerHost,
    level: LevelRef,
}

impl Engine<'_> {
    fn name_at(&self, pos: [i32; 3]) -> Option<String> {
        let state = self.level.block_state(self.host, pos)?;
        self.host.block_state_string(state)
    }
}

impl World for Engine<'_> {
    fn block(&self, pos: [i32; 3]) -> &str {
        match self.name_at(pos) {
            Some(name) => intern(short(&name)),
            None => AIR,
        }
    }

    fn surface(&self, x: i32, z: i32) -> i32 {
        (0..HEIGHT)
            .rev()
            .find(|&y| self.block([x, y, z]) != AIR)
            .unwrap_or(0)
    }

    fn height_limit(&self) -> i32 {
        HEIGHT
    }

    fn is_fluid(&self, id: &str) -> bool {
        matches!(id, "water" | "lava")
    }

    fn is_solid(&self, pos: [i32; 3]) -> bool {
        self.level
            .block_state(self.host, pos)
            .is_some_and(|state| matches!(self.host.block_states().replaceable(state), Some(false)))
    }

    fn has_tile_entity(&self, pos: [i32; 3]) -> bool {
        self.host.block_entity(self.level, pos).is_some()
    }

    fn tagged(&self, pos: [i32; 3], tag: &str) -> bool {
        self.level
            .block(self.host, pos)
            .and_then(|block| self.host.block_in_tag(block, tag))
            == Some(true)
    }

    fn raining(&self) -> bool {
        self.level.is_raining(self.host).unwrap_or(false)
    }

    fn thundering(&self) -> bool {
        self.level.is_thundering(self.host).unwrap_or(false)
    }
}

fn rng(seed: u64) -> impl FnMut(u32) -> u32 {
    let mut state = seed | 1;
    move |n| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        if n == 0 {
            0
        } else {
            (state % u64::from(n)) as u32
        }
    }
}

type SeenChunks = Mutex<HashSet<(i64, [i32; 2])>>;

static SEEN_CHUNKS: OnceLock<SeenChunks> = OnceLock::new();

fn first_seen(host: &dyn ServerHost, seed: i64, origin: [i32; 2]) -> bool {
    let seen = SEEN_CHUNKS.get_or_init(|| Mutex::new(HashSet::new()));
    let mut seen = seen.lock().unwrap_or_else(|e| e.into_inner());
    if !seen.insert((seed, origin)) {
        return false;
    }
    let Some(path) = ages::data_file(host, &format!("populated-{:x}.txt", seed as u64)) else {
        return false;
    };
    let line = format!("{} {}", origin[0], origin[1]);
    let done = std::fs::read_to_string(&path).unwrap_or_default();
    if done.lines().any(|known| known == line) {
        return false;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    use std::io::Write;
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        Ok(mut file) => writeln!(file, "{line}").is_ok(),
        Err(_) => false,
    }
}

const POPULATE_RADIUS: i32 = 6;

fn unseen_chunk(
    host: &dyn ServerHost,
    level: LevelRef,
    seed: i64,
    origin: [i32; 2],
) -> Option<[i32; 2]> {
    let fresh = {
        let seen = SEEN_CHUNKS.get_or_init(|| Mutex::new(HashSet::new()));
        let seen = seen.lock().unwrap_or_else(|e| e.into_inner());
        (0..=POPULATE_RADIUS)
            .flat_map(|ring| {
                (-ring..=ring).flat_map(move |dx| {
                    (-ring..=ring)
                        .filter(move |dz| dx.abs().max(dz.abs()) == ring)
                        .map(move |dz| [origin[0] + dx * 16, origin[1] + dz * 16])
                })
            })
            .find(|at| {
                !seen.contains(&(seed, *at)) && level.block(host, [at[0], 0, at[1]]).is_some()
            })
    }?;
    first_seen(host, seed, fresh).then_some(fresh)
}

pub fn stopped() {
    if let Some(seen) = SEEN_CHUNKS.get() {
        seen.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    blocks::stopped();
    volcano::stopped();
}

pub fn tick(host: &mut dyn ServerHost) {
    blocks::drain(host);
    for slot in 0..ages::AGES {
        if !commands::instability_enabled_for(slot) {
            continue;
        }
        let Some(spec) = ages::spec(slot) else {
            continue;
        };
        if spec.effects.is_empty() {
            continue;
        }
        let Some(level) = host.level(&ages::dimension(slot)) else {
            continue;
        };
        let Some(players) = level.online_players(&*host) else {
            continue;
        };
        let time = level.game_time(&*host).unwrap_or(0) as u64;
        for (index, player) in players.iter().enumerate() {
            let Some([x, _, z]) = player.entity().position(&*host) else {
                continue;
            };
            let origin = [(x.floor() as i32) & !15, (z.floor() as i32) & !15];
            let mut random = rng(time ^ ((slot as u64 + 1) << 32) ^ ((index as u64 + 1) << 48));
            let chunk = Chunk {
                origin,
                sections: [true; SECTIONS],
                active: true,
            };
            if let Some(fresh) = unseen_chunk(&*host, level, spec.seed, origin) {
                let difficulty = crate::config().difficulty.parse::<u8>().ok();
                let score = ex::instability::score::score(spec.instability, difficulty);
                let mut seeded = rng(spec.seed as u64
                    ^ ((fresh[0] as u32 as u64) << 32)
                    ^ (fresh[1] as u32 as u64));
                let around = Chunk {
                    origin: fresh,
                    sections: [true; SECTIONS],
                    active: true,
                };
                let placed = {
                    let engine = Engine {
                        host: &*host,
                        level,
                    };
                    instability::populate(&spec.effects, score, &engine, &around, &mut seeded)
                };
                for action in placed {
                    apply(host, level, action, &mut seeded, &players);
                }
            }
            let actions = {
                let engine = Engine {
                    host: &*host,
                    level,
                };
                instability::tick(&spec.effects, &engine, &chunk, &mut random)
            };
            for action in actions {
                apply(host, level, action, &mut random, &players);
            }
        }
    }
}

fn apply(
    host: &mut dyn ServerHost,
    level: LevelRef,
    action: Action,
    random: &mut dyn FnMut(u32) -> u32,
    players: &[PlayerRef],
) {
    match action {
        Action::Place { pos, block, meta } => {
            let name = if block.contains(':') {
                block
            } else {
                format!("minecraft:{block}")
            };
            let state = if name == unstable::DECAY_BLOCK {
                host.block_state_id(&format!("{name}[kind={meta}]"))
            } else {
                host.block_state_id(&name)
            };
            if let Some(state) = state {
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                let _ = level.set_block(host, pos, state, flags);
            }
        }
        Action::Volcano { pos } => volcano::erupt(host, level, pos),
        Action::RandomTick { pos } => {
            level.block_random_tick(host, pos);
        }
        Action::Explode {
            pos,
            power,
            fire,
            breaks,
        } => {
            let center = pos.map(|c| f64::from(c) + 0.5);
            let interaction = if breaks {
                ExplosionInteraction::Block
            } else {
                ExplosionInteraction::None
            };
            let _ = level.explode(
                host,
                None,
                center,
                power,
                fire,
                interaction,
                ExplosionSettings::default(),
            );
        }
        Action::Strike { pos } => {
            let at = pos.map(|c| f64::from(c) + 0.5);
            lightning_bolt::strike(host, level, at);
        }
        Action::Meteor { pos, velocity } => meteor::spawn(host, level, pos, velocity),
        Action::OnRandomEntity {
            effect,
            require_sky,
            origin,
        } => {
            let low = [f64::from(origin[0]), -64.0, f64::from(origin[1])];
            let high = [f64::from(origin[0] + 16), 320.0, f64::from(origin[1] + 16)];
            let mut candidates = Vec::new();
            for found in level.entities_in(&*host, low, high).unwrap_or_default() {
                let is_player = players.iter().any(|p| p.entity().id() == found.id());
                let fits = match &effect {
                    EntityEffect::Ignite { .. } => host.living(found).is_some(),
                    EntityEffect::Apply { audience, .. } => match (is_player, audience) {
                        (true, Audience::Players | Audience::Both) => true,
                        (false, Audience::Mobs | Audience::Both) => host.living(found).is_some(),
                        _ => false,
                    },
                };
                if fits {
                    candidates.push(found);
                }
            }
            if candidates.is_empty() {
                return;
            }
            let index = random(candidates.len() as u32) as usize;
            let entity = candidates.swap_remove(index);
            if require_sky {
                let Some([x, y, z]) = entity.position(&*host) else {
                    return;
                };
                let engine = Engine {
                    host: &*host,
                    level,
                };
                let roof = engine.surface(x.floor() as i32, z.floor() as i32);
                if y.floor() as i32 <= roof {
                    return;
                }
            }
            match effect {
                EntityEffect::Ignite { seconds } => {
                    if let Some(body) = host.entity(entity.id()) {
                        body.set_remaining_fire_ticks(host, seconds * 20);
                    }
                }
                EntityEffect::Apply {
                    status,
                    duration,
                    amplifier,
                    audience: _,
                } => {
                    let Some(key) = host.effect_key(status_id(&status)) else {
                        return;
                    };
                    if let Some(living) = host.living(entity) {
                        let effect = ActiveEffect::new(key, duration, amplifier, false, true, true);
                        living.add_effect(host, &effect);
                    }
                }
            }
        }
    }
}

fn status_id(status: &Status) -> &'static str {
    match status {
        Status::Blindness => "minecraft:blindness",
        Status::Confusion => "minecraft:nausea",
        Status::Regeneration => "minecraft:regeneration",
        Status::Fatigue => "minecraft:mining_fatigue",
        Status::Hunger => "minecraft:hunger",
        Status::Poison => "minecraft:poison",
        Status::Slowness => "minecraft:slowness",
        Status::JumpBoost => "minecraft:jump_boost",
        Status::Weakness => "minecraft:weakness",
    }
}
