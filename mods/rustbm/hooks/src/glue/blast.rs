use std::borrow::Cow;
use std::sync::{Mutex, OnceLock};

<<<<<<< HEAD
=======
use rustbm::blasts::{Act, Body, Budget, Cell, Class, Ground, Pos, Running, SavedBlast, Source};
use rustbm::explosive::What;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::eu::EU_ITEM;
use rekkit_hooks::{Game, machine};
use rustbm::blasts::{Act, Body, Budget, Cell, Class, Ground, Pos, Running, SavedBlast, Source};
use rustbm::explosive::What;

use super::movers;
use super::protection;

const BODY_SIZE: [f64; 3] = [0.6, 1.8, 0.6];
const MAX_DISCHARGES: usize = 100_000;
const END: &str = "minecraft:the_end";
const OVERWORLD: &str = "minecraft:overworld";

const EFFECT_NAMES: [&str; 8] = [
    "minecraft:blindness",
    "minecraft:hunger",
    "minecraft:nausea",
    "minecraft:slowness",
    "minecraft:weakness",
    "rustbm:toxin",
    "rustbm:virus",
    "rustbm:frost_bite",
];

static RUNNING: Mutex<Vec<(String, Vec<Running>)>> = Mutex::new(Vec::new());

static SAVED: AttachmentType<Vec<SavedBlast>> = AttachmentType {
    namespace: "rustbm",
    name: "blasts",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |saved| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, saved);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

const PARTICLE_NAMES: [(&str, &str); 5] = [
    ("portal", "minecraft:portal"),
    ("explode", "minecraft:poof"),
    ("hugeexplosion", "minecraft:explosion_emitter"),
    ("smoke", "minecraft:smoke"),
    ("minecraft:large_smoke", "minecraft:large_smoke"),
];
static PARTICLES: OnceLock<Vec<(&'static str, ParticleKey)>> = OnceLock::new();
static EFFECTS: OnceLock<Vec<(&'static str, EffectKey)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let particles: Vec<(&'static str, ParticleKey)> = PARTICLE_NAMES
        .iter()
        .map(|&(name, id)| (name, r.particle_key(id)))
        .collect();
    PARTICLES.get_or_init(|| particles);
    let effects: Vec<(&'static str, EffectKey)> = EFFECT_NAMES
        .iter()
        .map(|&name| (name, r.effect_key(name)))
        .collect();
    EFFECTS.get_or_init(|| effects);
}

pub(super) fn start(dimension: &str, what: What, source: Source, center: [f64; 3]) {
    let made = Running::new(what, source, center);
    if let Some(blast) = made {
        put_back(dimension, vec![blast]);
    }
}

pub fn forget(dimension: &str) {
    if let Ok(mut all) = RUNNING.lock() {
        all.retain(|(name, _)| name != dimension);
    }
}

fn banned_blast(host: &dyn ServerHost, dimension: &str, blast: &Running) -> bool {
    protection::banned(
        host,
        dimension,
        blast.center.map(|c| c.floor() as i32),
        blast.what,
    )
}

pub(super) fn lag(dimension: &str, center: [f64; 3], range: f64) {
    if let Ok(mut all) = RUNNING.lock() {
        for (name, blasts) in all.iter_mut() {
            if name.as_str() == dimension {
                blasts.retain(|b| !within(center, b.center, range));
            }
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let blasts = match take(level.dimension_id()) {
        Some(blasts) => blasts,
        None => {
            put_back(level.dimension_id(), Vec::new());
            restore(host)
        }
    };
    if blasts.is_empty() {
        return;
    }
    let mut budget = Budget::default();
    let centres: Vec<[f64; 3]> = blasts.iter().map(|b| b.center).collect();
    let mut kept: Vec<Running> = Vec::new();

    let mut ended: Vec<([f64; 3], f64)> = Vec::new();
    for (index, mut blast) in blasts.into_iter().enumerate() {
        if level.block_state(&*host, cell_of(blast.center)).is_none() {
            kept.push(blast);
            continue;
        }

        let disabled = blast.age == 0
            && matches!(blast.what, What::Kind(kind) if protection::disabled(&*host, kind));
        if disabled || banned_blast(&*host, level.dimension_id(), &blast) {
            continue;
        }
        let others: Vec<[f64; 3]> = centres
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, at)| *at)
            .collect();
        let (entities, bodies) = bodies_near(host, level, blast.center, blast.blast.reach());
        let mut game = Game::at(host, level);
        let mut acts = Vec::new();
        let finished = {
            let mut ground = Engine {
                game: &mut game,
                centre: blast.center,
                others: &others,
                bodies: &bodies,
            };
            blast.tick(&mut ground, &bodies, &mut acts, &mut budget)
        };
        ended.extend(acts.iter().filter_map(|act| match act {
            Act::EndBlasts { range } => Some((blast.center, *range)),
            _ => None,
        }));
        carry(&mut game, &entities, acts);
        if !finished {
            kept.push(blast);
        }
    }
    kept.retain(|b| !ended.iter().any(|&(at, range)| within(at, b.center, range)));

    let saved = kept.iter().map(Running::saved).collect();
    if let Err(error) = SAVED.set(host, Holder::Level, saved) {
        log::error!("rustbm's blasts were not saved: {error:?}");
    }
    put_back(level.dimension_id(), kept);
}

fn take(dimension: &str) -> Option<Vec<Running>> {
    let mut all = RUNNING.lock().ok()?;
    let (_, list) = all.iter_mut().find(|(name, _)| name == dimension)?;
    Some(std::mem::take(list))
}

fn put_back(dimension: &str, blasts: Vec<Running>) {
    let Ok(mut all) = RUNNING.lock() else {
        return;
    };
    match all.iter_mut().find(|(name, _)| name == dimension) {
        Some((_, list)) => list.extend(blasts),
        None => all.push((dimension.to_string(), blasts)),
    }
}

fn restore(host: &mut dyn ServerHost) -> Vec<Running> {
    SAVED
        .get_existing(host, Holder::Level)
        .ok()
        .flatten()
        .unwrap_or_default()
        .into_iter()
        .filter_map(Running::restore)
        .collect()
}

pub(super) fn within(a: [f64; 3], b: [f64; 3], range: f64) -> bool {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>() < range * range
}

pub(super) fn cell_of(p: [f64; 3]) -> Pos {
    p.map(|k| k.floor() as i32)
}

pub(super) fn bodies_near(
    host: &mut dyn ServerHost,
    level: LevelRef,
    centre: [f64; 3],
    reach: f64,
) -> (Vec<EntityRef>, Vec<Body>) {
    let lo = centre.map(|c| c - reach);
    let hi = centre.map(|c| c + reach);
    let found = level.entities_in(host, lo, hi).unwrap_or_default();
    let mut entities = Vec::new();
    let mut bodies = Vec::new();
    for entity in found {
        let ro: &dyn ServerHost = &*host;
        let Some(pos) = entity.position(ro) else {
            continue;
        };
        let size = entity
            .bounding_box(ro)
            .map_or(BODY_SIZE, |[lo, hi]| std::array::from_fn(|a| hi[a] - lo[a]));
        let kind = entity.kind(ro).map(|k| k.id(ro)).unwrap_or_default();
        let living = ro.living(entity);
        let creative = living
            .and_then(|living| living.player(ro))
            .and_then(|player| player.is_creative(ro))
            .unwrap_or(false);
        let tags = entity.tags(ro).unwrap_or_default();
        if movers::is_shot(&kind, &tags) {
            continue;
        }
        let class = if ro.item_entity(entity).is_some() {
            Class::Item
        } else if tags.iter().any(|tag| tag == "icbm_missile") {
            Class::Missile
        } else if tags.iter().any(|tag| tag == "icbm_flying_block") {
            Class::Flying
        } else {
            Class::Other
        };
        bodies.push(Body {
            id: entities.len() as u32,
            pos,
            size,
            kind,
            class,
            creative,
            living: living.is_some(),
        });
        entities.push(entity);
    }
    (entities, bodies)
}

struct Engine<'a, 'b, 'c> {
    game: &'a mut Game<'b>,
    centre: [f64; 3],

    others: &'c [[f64; 3]],
    bodies: &'c [Body],
}

impl Ground for Engine<'_, '_, '_> {
    fn block(&self, pos: Pos) -> Option<Cell> {
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        let state = level.block_state(host, pos)?;
        let states = host.block_states();
        Some(Cell {
            id: state.block().id(host).to_string(),
            resistance: states.explosion_resistance(state).unwrap_or(0.0),
            hardness: states.destroy_speed(state).unwrap_or(0.0),
            solid: holds_fire(states.collision(state)),
            fluid: level
                .fluid_state(host, pos)
                .is_some_and(|fluid| !fluid.is_empty()),
            air: states.is_air(state).unwrap_or(true),
        })
    }

    fn random(&mut self) -> f64 {
        const STEPS: u32 = 1 << 24;
        f64::from(roll(&mut *self.game, STEPS)) / f64::from(STEPS)
    }

    fn exposure(&self, body: u32) -> f64 {
        let Some(body) = self.bodies.iter().find(|b| b.id == body) else {
            return 0.0;
        };
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        let step: [f64; 3] = body.size.map(|s| 1.0 / (s * 2.0 + 1.0));
        let count: [usize; 3] = step.map(|s| (1.0 / s).floor() as usize + 1);
        let offset: [f64; 3] =
            std::array::from_fn(|a| (1.0 - (1.0 / step[a]).floor() * step[a]) / 2.0);
        let low = [
            body.pos[0] - body.size[0] / 2.0,
            body.pos[1],
            body.pos[2] - body.size[2] / 2.0,
        ];
        let mut seen = 0u32;
        for i in 0..count[0] {
            for j in 0..count[1] {
                for k in 0..count[2] {
                    let at = [
                        low[0] + i as f64 * step[0] * body.size[0] + offset[0],
                        low[1] + j as f64 * step[1] * body.size[1],
                        low[2] + k as f64 * step[2] * body.size[2] + offset[2],
                    ];
                    let clear = level
                        .clip(host, at, self.centre, ClipBlock::Collider, ClipFluid::None)
                        .is_some_and(|hit| hit.miss);
                    seen += u32::from(clear);
                }
            }
        }
        let total = count.iter().product::<usize>() as f64;
        f64::from(seen) / total
    }

    fn day_time(&self) -> i64 {
        self.game
            .level
            .day_time(&*self.game.host)
            .unwrap_or_default()
    }

    fn open_sky(&self, pos: Pos) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        level.can_see_sky(host, pos) == Some(true) && level.is_raining(host) == Some(false)
    }

    fn blast_near(&self, range: f64) -> bool {
        self.others.iter().any(|&at| within(at, self.centre, range))
    }

    fn height(&self) -> (i32, i32) {
        let (low, tall) = self.game.native_world_height();
        (low, low + tall)
    }
}

fn holds_fire(shape: Option<StateCollision>) -> bool {
    match shape {
        Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) => !boxes.is_empty(),
        Some(_) => true,
        None => false,
    }
}

pub(super) fn roll(game: &mut Game, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    roll.and_then(Result::ok).map_or(0, i32::unsigned_abs)
}

fn namespaced(name: &str) -> Cow<'_, str> {
    if name.contains(':') {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(format!("minecraft:{name}"))
    }
}

fn effect_of(name: &str) -> Option<EffectKey> {
    EFFECTS
        .get()?
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, key)| key)
}

fn dimension_of(game: &Game) -> String {
    game.level.dimension_id().to_string()
}

pub(super) fn carry(game: &mut Game, entities: &[EntityRef], acts: Vec<Act>) {
    let level = game.level;
    for act in acts {
        match act {
            Act::Remove { pos, .. } if super::explosive::is_explosive(game, pos) => {
                super::explosive::prime(game.host, game.level, pos, true);
            }
            Act::Remove { pos, .. } if super::explosive::chain_tnt(game, pos) => {}
            Act::Remove { pos, drops, .. } => {
                for mut stack in game.block_drops(pos) {
                    let kept = (0..stack.count)
                        .filter(|_| (roll(game, 1000) as f32) < drops * 1000.0)
                        .count();
                    stack.count = kept as u32;
                    if stack.count > 0 {
                        game.pop_resource(pos, stack);
                    }
                }
                game.set_block(pos, "minecraft:air");
            }
            Act::Set { pos, id } => {
                game.set_block(pos, &namespaced(&id));
            }
            Act::Lift {
                pos,
                motion,
                spin,
                gravity,
            } => lift(game.host, level, pos, motion, spin, gravity),
            Act::Light { pos } => light(game.host, pos),
            Act::Drain { pos } => drain(game.host, pos),
            Act::Hurt { body, amount } => {
                if let Some(&entity) = entities.get(body as usize) {
                    entity.hurt(game.host, "minecraft:explosion", amount as f32, None, None);
                }
            }
            Act::Struck { body, amount, by } => {
                if let Some(&entity) = entities.get(body as usize) {
                    entity.hurt(game.host, by, amount as f32, None, None);
                }
            }
            Act::Ignite { body, seconds } => {
                if let Some(&entity) = entities.get(body as usize) {
                    let ticks = i32::try_from(seconds.saturating_mul(20)).unwrap_or(i32::MAX);
                    entity.set_remaining_fire_ticks(game.host, ticks);
                }
            }
            Act::Effect {
                body,
                name,
                ticks,
                amplifier,
            } => {
                if let (Some(&entity), Some(key)) = (entities.get(body as usize), effect_of(name))
                    && let Some(living) = game.host.living(entity)
                {
                    let effect = ActiveEffect::new(key, ticks, amplifier, false, true, true);
                    living.add_effect(game.host, &effect);
                }
            }
            Act::ToEnd { body } => {
                if let Some(&entity) = entities.get(body as usize) {
                    to_end(game.host, entity);
                }
            }
            Act::Swap { body, to } => {
                if let Some(&entity) = entities.get(body as usize) {
                    let dimension = dimension_of(game);
                    swap(game.host, &dimension, entity, to);
                }
            }
            Act::Discard { body } => {
                if let Some(&entity) = entities.get(body as usize) {
                    entity.discard(game.host);
                }
            }
            Act::Spawn { kind, at } => {
                let dimension = dimension_of(game);
                game.host
                    .summon(&dimension, &namespaced(kind), at, Compound::default());
            }
            Act::Explode { at, power, fire } => {
                let _ = level.explode(
                    game.host,
                    None,
                    at,
                    power,
                    fire,
                    ExplosionInteraction::Block,
                    ExplosionSettings::default(),
                );
            }
            Act::Detonate { body } => {
                if let Some(&entity) = entities.get(body as usize) {
                    super::missile::set_off(game, entity);
                }
            }
            Act::Regenerate { pos } => {
                let chunk = [pos[0] >> 4, pos[2] >> 4];
                if let Err(error) = level.regenerate_chunks(game.host, &[chunk]) {
                    log::error!("RustBM Rejuvenation Failed! {error:?}");
                }
            }
            Act::Rise { body, by, below } => {
                if let Some(&entity) = entities.get(body as usize)
                    && let Some([x, y, z]) = entity.velocity(game.host)
                    && y < below
                {
                    set_motion(game.host, entity, [x, y + by, z]);
                }
            }
            Act::EmpMissiles { centre, radius } => super::missile::emp(game, centre, radius),
            Act::EmpBody { body } => {
                if let Some(&entity) = entities.get(body as usize) {
                    emp_body(game, entity);
                }
            }
            Act::EndBlasts { .. } => {}
            Act::Settle { centre, radius, up } => {
                super::movers::settle_floating(game.host, level, centre, radius, up);
            }
            Act::SoftFall { body } => {
                if let Some(&entity) = entities.get(body as usize) {
                    entity.reset_fall_distance(game.host);
                }
            }
            Act::Beam { at, color } => beam(game.host, level, at, color),
            Act::DayTime(time) => {
                let _ = level.set_clock_time(game.host, time);
            }
            Act::Fragment {
                at,
                motion,
                anvil,
                burning,
                explosive,
            } => fragment(game.host, level, at, motion, anvil, burning, explosive),
            Act::Next { what, at, grenade } => {
                let dimension = dimension_of(game);
                let source = Source {
                    grenade,
                    ..Source::default()
                };
                start(&dimension, what, source, at);
            }
            Act::Sound {
                name,
                at,
                volume,
                pitch,
            } => game.play_sound(&namespaced(name), at, volume, pitch),
            Act::Push { body, motion } => {
                if let Some(&entity) = entities.get(body as usize)
                    && !movers::push(entity, motion)
                    && let Some(velocity) = entity.velocity(game.host)
                {
                    let pushed = std::array::from_fn(|i| velocity[i] + motion[i]);
                    set_motion(game.host, entity, pushed);
                }
            }
            Act::Particles { name, at, motion } => particles(game, name, at, motion),
        }
    }
}

fn set_motion(host: &mut dyn ServerHost, entity: EntityRef, velocity: [f64; 3]) {
    let player = host.living(entity).and_then(|living| living.player(&*host));
    match player {
        Some(player) => player.set_velocity(host, velocity),
        None => entity.set_velocity(host, velocity),
    };
}

fn emp_body(game: &mut Game, entity: EntityRef) {
    let tags = entity.tags(&*game.host).unwrap_or_default();
    if super::explosive::is_lit(&tags) {
        entity.discard(game.host);
        return;
    }
    let Some(player) = game
        .host
        .living(entity)
        .and_then(|living| living.player(&*game.host))
    else {
        return;
    };
    discharge(game.host, player);
}

fn discharge(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    for (slot, stack) in slots {
        let discharged = if stack.item().id(&*host).starts_with("rustbm:") {
            if super::handheld::joules(&stack) <= 0.0 {
                continue;
            }
            let mut discharged = stack;
            super::handheld::set_joules(&mut discharged, 0.0);
            discharged
        } else {
            let Some(discharged) = emptied(host, stack) else {
                continue;
            };
            discharged
        };
        if let Err(error) = player.set_inventory_slot(host, slot, Some(discharged)) {
            log::error!("the EMP's discharge was not kept: {error:?}");
        }
    }
}

fn emptied(host: &mut dyn ServerHost, stack: ItemStack) -> Option<ItemStack> {
    if !EU_ITEM.covers(&*host, stack.item()) {
        return None;
    }
    host.transaction(|host, tx| {
        let place = host.scratch_stack(tx, stack).ok().flatten().ok_or(())?;
        let cell = place.capability(host, &EU_ITEM).ok_or(())?;
        let takes = (0..MAX_DISCHARGES)
            .take_while(|_| cell.discharge(host, i32::MAX, i32::MAX, false) > 0)
            .count();
        if takes == 0 {
            return Err(());
        }
        host.scratch_take(tx, &place).ok_or(())
    })
    .ok()
}

fn to_end(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let (target, pos) = if level.dimension_id() == END {
        (OVERWORLD, [0.5, 100.0, 0.5])
    } else {
        (END, [100.5, 50.0, 0.5])
    };
    entity.teleport_to_level(host, target, pos, None);
}

fn swap(host: &mut dyn ServerHost, dimension: &str, entity: EntityRef, to: &str) {
    let Some(pos) = entity.position(&*host) else {
        return;
    };
    host.summon(dimension, &namespaced(to), pos, Compound::default());
    entity.discard(host);
}

pub(super) fn lift(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    motion: [f64; 3],
    spin: [f32; 2],
    gravity: f32,
) {
    super::flying_block::lift(host, level, pos, motion, spin, gravity);
}

pub(super) fn light(host: &mut dyn ServerHost, pos: Pos) {
    let Some(level) = Game::new(host).map(|game| game.level) else {
        return;
    };
    super::explosive::prime(host, level, pos, true);
}

pub(super) fn drain(host: &mut dyn ServerHost, pos: Pos) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos).starts_with("rustbm:") {
        if !super::camouflage::emp(&mut game, pos) {
            super::machine::drain(&mut game, pos);
        }
    } else if let Some(store) = rekkit_hooks::eu::storage(&mut game, pos) {
        store.set_stored(game.host, 0);
    }
}

pub(super) fn beam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    color: Option<[f32; 3]>,
) {
    super::fragment::beam(host, level, at, color);
}

pub(super) fn fragment(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    motion: [f64; 3],
    anvil: bool,
    burning: bool,
    explosive: bool,
) {
    super::fragment::throw(host, level, at, motion, anvil, burning, explosive);
}

fn particles(game: &mut Game, name: &str, at: [f64; 3], motion: [f64; 3]) {
    let key = PARTICLES
        .get()
        .and_then(|all| all.iter().find(|(known, _)| *known == name));
    if let Some(&(_, key)) = key {
        let options = ParticleOptions::simple(key);
        game.level
            .send_particles(game.host, &options, None, at, motion, 1.0, 0);
    }
}
