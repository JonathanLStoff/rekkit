//! Glue for the thrown and shot entities: the alumentum and the frost shard.
//!
//! Both are thrown types on the snowball template. The alumentum flies as the template does, which is the
//! original's own flight; only its impact is ours. The shard is steered: before each of its ticks this file
//! works out the step the original would take and gives the engine the velocity that makes it.

use super::at_rest::{self, Rest, landing};
use super::{shard_fade, special_items};
use crate::glue::client::particle_light::{self, BLACK, SPARKLE_SIZE, Swell, WHITE};
use crate::glue::client::particles;
use mod_api::*;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub const ALUMENTUM: &str = "thaumrust_3:alumentum";
pub const FROST_SHARD: &str = "thaumrust_3:frost_shard";
const FIREBAT: &str = "thaumrust_3:firebat";

/// The speed a hand throws alumentum at, and a dispenser's speed and spread.
const HAND_SPEED: f32 = 0.75;
const DISPENSER_SPEED: f64 = 1.1;
const DISPENSER_SPREAD: f64 = 6.0;
const BLAST: f32 = 1.5;
/// The level event of a dispenser shooting a fireball (1009 in the original's version).
const FIREBALL_EVENT: i32 = 1018;

/// What the engine does to a thrown entity's velocity before it moves it: gravity, then drag, then the move, all
/// after `entity_tick_pre`, so a velocity set there counts in the same tick.
const ENGINE_GRAVITY: f64 = 0.03;
const ENGINE_DRAG: f64 = 0.99;
const ENGINE_WATER_DRAG: f64 = 0.8;

const SHARD_GRAVITY: f64 = 0.05;
const REST_TICKS: i32 = 200;
/// The ticks a shard cannot hit who shot it.
const OWNER_SAFE_TICKS: i32 = 5;

/// The large fireball, which a hit sends where the shooter looks.
const FIREBALL: &str = "minecraft:fireball";
/// The armour in the order the original looks through it for Thorns.
const ARMOUR: [EquipmentSlot; 4] = [
    EquipmentSlot::Feet,
    EquipmentSlot::Legs,
    EquipmentSlot::Chest,
    EquipmentSlot::Head,
];

static BUBBLE: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = BUBBLE.set(r.particle_key("minecraft:bubble"));
}

/// What a frost shard remembers between ticks.
#[derive(Clone, Debug, PartialEq)]
struct Shard {
    damage: f64,
    /// It has moved since it was made or came loose: drag and gravity apply before the next step.
    flown: bool,
    air: i32,
    /// The block it lies on and that block's state, and for how long it has lain.
    on: Option<([i32; 3], String)>,
    rest: i32,
    /// The speed it lay down with: some of it is left when it comes loose.
    left: [f64; 3],
}

impl Default for Shard {
    fn default() -> Self {
        Self {
            damage: 1.0,
            flown: false,
            air: 0,
            on: None,
            rest: 0,
            left: [0.0; 3],
        }
    }
}

static SHARD: AttachmentType<Shard> = AttachmentType {
    namespace: "thaumrust_3",
    name: "frost_shard",
    default: Shard::default,
    codec: Some(AttachmentCodec {
        encode: |shard| Ok(shard.save()),
        decode: |nbt| Ok(Shard::load(nbt)),
    }),
    copy_on_death: false,
    sync: false,
};

/// How a shard lies, for its renderer.
static LYING: AttachmentType<Rest> = AttachmentType {
    namespace: "thaumrust_3",
    name: "frost_shard_lying",
    default: Rest::default,
    codec: Some(AttachmentCodec {
        encode: |lying| Ok(lying.save()),
        decode: |nbt| Rest::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: true,
};

/// The keys of [`Shard::left`].
const LEFT: [&str; 3] = ["left_x", "left_y", "left_z"];

impl Shard {
    fn save(&self) -> Compound {
        let mut nbt = Compound::default();
        nbt.insert("damage".into(), Tag::Double(self.damage.to_bits()));
        nbt.insert("flown".into(), Tag::Byte(i8::from(self.flown)));
        nbt.insert("air".into(), Tag::Int(self.air));
        nbt.insert("rest".into(), Tag::Int(self.rest));
        for (key, v) in LEFT.into_iter().zip(self.left) {
            nbt.insert(key.into(), Tag::Double(v.to_bits()));
        }
        if let Some(([x, y, z], state)) = &self.on {
            nbt.insert("x".into(), Tag::Int(*x));
            nbt.insert("y".into(), Tag::Int(*y));
            nbt.insert("z".into(), Tag::Int(*z));
            nbt.insert("on".into(), Tag::String(state.as_str().into()));
        }
        nbt
    }

    fn load(nbt: &Compound) -> Self {
        let int = |key: &str| match nbt.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value),
            _ => None,
        };
        let double = |key: &str| match nbt.get(&key.into()) {
            Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)),
            _ => None,
        };
        let on = match (int("x"), int("y"), int("z"), nbt.get(&"on".into())) {
            (Some(x), Some(y), Some(z), Some(Tag::String(state))) => {
                state.to_string().ok().map(|state| ([x, y, z], state))
            }
            _ => None,
        };
        Self {
            damage: double("damage").unwrap_or(1.0),
            flown: matches!(nbt.get(&"flown".into()), Some(Tag::Byte(1))),
            air: int("air").unwrap_or(0),
            on,
            rest: int("rest").unwrap_or(0),
            left: LEFT.map(|key| double(key).unwrap_or(0.0)),
        }
    }
}

// The rules, without the game.

fn length(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

/// What a shard's hit takes: speed times damage, rounded up. Against what fears frost (`weak`) twice the
/// damage, cut to a whole number, stands in for the speed.
fn hit_damage(speed: f64, damage: f64, weak: bool) -> f32 {
    let force = if weak { (damage * 2.0).trunc() } else { speed };
    // Through f32, as the original: 0.8 x 1 must not round up past a stray last bit.
    ((force as f32) * (damage as f32)).ceil()
}

fn fears_frost(kind: &str) -> bool {
    matches!(kind, "minecraft:blaze" | "minecraft:enderman" | FIREBAT)
}

/// Whether a shard breaks a block of this hardness.
fn breaks(hardness: f32) -> bool {
    hardness > -1.0 && hardness <= 0.33
}

/// Whether a shard that meets this face stays there: a floor, or anything once it is slow.
fn settles(normal: [i32; 3], v: [f64; 3]) -> bool {
    normal == [0, 1, 0] || v.iter().all(|c| c.abs() < 0.1)
}

/// The velocity off a wall: straight out of it, at about a tenth. `spread` is a draw from -1 to 1 an axis.
fn bounce(normal: [i32; 3], v: [f64; 3], spread: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| f64::from(normal[i]) * v[i].abs() * (0.1 + spread[i] * 0.1))
}

/// What is left of a lying shard's speed when it comes loose, for a draw from 0 to 1 an axis.
fn loosened(left: [f64; 3], draws: [f32; 3]) -> [f64; 3] {
    std::array::from_fn(|i| left[i] * f64::from(draws[i]) * 0.2)
}

/// Whether something that is not alive stops a shard: what a player can hit, in the original's version.
fn stops_a_shard(kind: &str) -> bool {
    const KINDS: [&str; 9] = [
        "boat",
        "raft",
        "minecart",
        "end_crystal",
        "item_frame",
        "painting",
        ":fireball",
        ":tnt",
        ":falling_block",
    ];
    KINDS.iter().any(|end| kind.ends_with(end))
}

/// The damage Thorns of this level answers a hit with, for two draws from 0 to 1. None when it does not.
fn thorns_damage(level: u32, [chance, force]: [f32; 2]) -> Option<f32> {
    if chance >= 0.15 * level as f32 {
        return None;
    }
    Some(if level > 10 {
        (level - 10) as f32
    } else {
        1.0 + (force * 4.0).floor().min(3.0)
    })
}

/// Water in a cell: how high, from 1 to 8, and how it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Water {
    amount: u8,
    falling: bool,
    source: bool,
}

/// Whether this water flows on no more: a source, or a height that the water around it holds up. Its next tick
/// would leave it as it is, which is when the original's version made it still water. `above` is whether there is
/// water over it, `sides` how high the water beside it is.
fn is_still(own: Water, above: bool, sides: [u8; 4]) -> bool {
    if own.source {
        return true;
    }
    if own.falling || above {
        return own.falling && above;
    }
    let fed = sides.into_iter().max().unwrap_or(0).saturating_sub(1);
    fed > 0 && own.amount == fed
}

/// Drag, then gravity, between two steps of a shard.
fn slowed(v: [f64; 3], wet: bool) -> [f64; 3] {
    let drag = if wet { 0.1 } else { 0.99 };
    [v[0] * drag, v[1] * drag - SHARD_GRAVITY, v[2] * drag]
}

/// The velocity to give the engine so that, its own gravity and drag applied, the entity moves by `step`.
fn for_engine(step: [f64; 3], wet: bool) -> [f64; 3] {
    let drag = if wet { ENGINE_WATER_DRAG } else { ENGINE_DRAG };
    let [x, y, z] = step.map(|c| c / drag);
    [x, y + ENGINE_GRAVITY, z]
}

/// A direction made a throw: normalised, spread by a gaussian draw an axis, times the speed.
fn throw(way: [f64; 3], gauss: [f64; 3], spread: f64, speed: f64) -> [f64; 3] {
    let far = length(way);
    if far == 0.0 {
        return [0.0; 3];
    }
    std::array::from_fn(|i| (way[i] / far + gauss[i] * 0.0075 * spread) * speed)
}

/// A dispenser's aim: along its facing and 0.1 up. The original's dispensers could not face up or down.
fn dispenser_aim(normal: [i32; 3]) -> [f64; 3] {
    let [x, y, z] = normal.map(f64::from);
    [x, y + 0.1, z]
}

/// The speed of a Wand of Frost's shard: the original's constructor makes 1.5 of the speed it is given.
fn shard_speed(potency: u32) -> f64 {
    (1.0 + f64::from(potency) / 2.0) * 1.5
}

/// The pitch of the throwing sound for a draw from 0 to 1.
fn throw_pitch(draw: f32) -> f32 {
    0.4 / (draw * 0.4 + 0.8)
}

/// The pitch of a shard's hit for a draw from 0 to 1.
fn hit_pitch(draw: f32) -> f32 {
    1.2 / (draw * 0.2 + 0.9)
}

/// The velocity of a shard at rest and whether it is without gravity: still while its block is there, then falling
/// again from the speed `loose`.
fn grounded(block_stays: bool, loose: [f64; 3]) -> ([f64; 3], bool) {
    if block_stays {
        ([0.0; 3], true)
    } else {
        (loose, false)
    }
}

/// How far into the floor a shard has sunk after lying `ticks`.
fn sunk(ticks: f32) -> f32 {
    ticks.clamp(0.0, REST_TICKS as f32) / REST_TICKS as f32 * 0.2
}

/// How much of a shard still shows after lying `ticks`: all of it for 50, then ever less.
fn shown(ticks: f32) -> f32 {
    ((REST_TICKS as f32 - ticks) / 150.0).clamp(0.0, 1.0)
}

/// The sizes of a shard's two crystals, drawn from its entity id so that they stay the same.
fn crystal_sizes(id: u32) -> [[f32; 3]; 2] {
    let mut random = LegacyRandom::new(i64::from(id));
    [(); 2].map(|()| [(); 3].map(|()| 0.1 + random.next_float() * 0.1))
}

fn normal(face: BlockFace) -> [i32; 3] {
    match face {
        BlockFace::Down => [0, -1, 0],
        BlockFace::Up => [0, 1, 0],
        BlockFace::North => [0, 0, -1],
        BlockFace::South => [0, 0, 1],
        BlockFace::West => [-1, 0, 0],
        BlockFace::East => [1, 0, 0],
        _ => [0; 3],
    }
}

fn facing(direction: Direction) -> [i32; 3] {
    match direction {
        Direction::Down => [0, -1, 0],
        Direction::Up => [0, 1, 0],
        Direction::North => [0, 0, -1],
        Direction::South => [0, 0, 1],
        Direction::West => [-1, 0, 0],
        Direction::East => [1, 0, 0],
    }
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// Where an alumentum explodes. The original's impact comes before the tick's move, so the blast begins in the air
/// where the tick `began`; the engine has by then put the entity on the `hit` point, which can lie in the wall's own
/// block, and a hard wall would swallow the blast.
fn blast_place(began: Option<[f64; 3]>, hit: [f64; 3]) -> [f64; 3] {
    began.unwrap_or(hit)
}

// Draws from the level.

/// `N` draws from 0 to 1.
fn draws<const N: usize>(host: &mut dyn ServerHost, level: LevelRef) -> [f32; N] {
    let drawn = level.with_random(host, |random| [(); N].map(|()| random.next_float()));
    drawn.unwrap_or([0.5; N])
}

/// Three differences of two draws, each from -1 to 1.
fn spreads(host: &mut dyn ServerHost, level: LevelRef) -> [f64; 3] {
    let d: [f32; 6] = draws(host, level);
    std::array::from_fn(|i| f64::from(d[2 * i] - d[2 * i + 1]))
}

fn gaussians(host: &mut dyn ServerHost, level: LevelRef) -> [f64; 3] {
    let drawn = level.with_random(host, |random| [(); 3].map(|()| random.next_gaussian()));
    drawn.unwrap_or([0.0; 3])
}

// Throwing.

/// A player throws alumentum: the bow's sound and the projectile. The caller uses up the item, and must keep
/// the engine from throwing it as a snowball too. False when nothing was thrown.
pub fn throw_alumentum(
    host: &mut dyn ServerHost,
    level: LevelRef,
    owner: LivingRef,
    stack: &ItemStack,
) -> bool {
    let Ok(kind) = Identifier::parse(ALUMENTUM) else {
        return false;
    };
    let thrown = host.spawn_projectile_from_rotation(owner, &kind, stack, 0.0, HAND_SPEED, 1.0);
    if thrown.is_none() {
        return false;
    }
    let [draw] = draws(host, level);
    if let Some(at) = owner.entity().position(&*host) {
        let pitch = throw_pitch(draw);
        let source = SoundSource::Players;
        level.play_sound(host, "minecraft:entity.arrow.shoot", at, source, 0.3, pitch);
    }
    true
}

/// `dispense_item` for the alumentum item: throws one a pulse. None for any other stack, or when nothing could
/// be thrown, so that the dispenser drops it.
pub fn dispense_alumentum(
    host: &mut dyn ServerHost,
    event: &DispenseItemEvent<'_>,
) -> Option<Dispensed> {
    if event.stack.item().id(&*host) != ALUMENTUM {
        return None;
    }
    let level = host.level(event.dimension)?;
    let way = facing(event.facing);
    let at = std::array::from_fn(|i| f64::from(event.pos[i]) + 0.5 + f64::from(way[i]) * 0.7);
    let gauss = gaussians(host, level);
    let motion = throw(dispenser_aim(way), gauss, DISPENSER_SPREAD, DISPENSER_SPEED);
    host.summon(event.dimension, ALUMENTUM, at, moving(motion))?;
    let left = event.stack.count() - 1;
    let rest = (left > 0).then(|| {
        let mut rest = event.stack.clone();
        if let Err(error) = rest.set_count(left) {
            log::error!("a dispenser's alumentum was not used up: {error:?}");
        }
        rest
    });
    Some((rest, FIREBALL_EVENT))
}

/// The Wand of Frost, at `potency`, shoots a shard from half a block before the eyes. False when none was shot.
pub fn shoot_frost_shard(
    host: &mut dyn ServerHost,
    dimension: &str,
    owner: LivingRef,
    potency: u32,
) -> bool {
    let shooter = owner.entity();
    let (Some(level), Some(eyes), Some(look), Some([yaw, _])) = (
        host.level(dimension),
        shooter.eye_position(&*host),
        shooter.view_vector(&*host),
        shooter.rotation(&*host),
    ) else {
        return false;
    };
    let yaw = f64::from(yaw).to_radians();
    let hand = [-yaw.cos() * 0.16, -0.15, -yaw.sin() * 0.16];
    let at = add(add(eyes, hand), look.map(|c| c * 0.5));
    let way = add(look, spreads(host, level).map(|c| c * 0.05));
    let gauss = gaussians(host, level);
    let motion = throw(way, gauss, 1.0, shard_speed(potency));
    let Some(id) = host.summon(dimension, FROST_SHARD, at, moving(motion)) else {
        return false;
    };
    let shot = host.entity(id).and_then(|shard| host.projectile(shard));
    if let Some(shot) = shot {
        shot.set_owner(host, Some(shooter));
    }
    true
}

fn moving(motion: [f64; 3]) -> Compound {
    let motion = motion.map(|c| Tag::Double(c.to_bits()));
    [("Motion".into(), Tag::List(motion.into()))].into()
}

// The hooks.

/// `projectile_impact`: the alumentum explodes where its tick began; the shard finds its own hits, so the engine's
/// never count. True cancels the impact.
pub fn impact(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) -> bool {
    if event.kind == FROST_SHARD {
        return true;
    }
    if event.kind != ALUMENTUM {
        return false;
    }
    let (Some(level), Some(entity)) = (host.level(event.dimension), host.entity(event.projectile))
    else {
        return true;
    };
    let at = blast_place(entity.previous_position(&*host), event.at);
    entity.discard(host);
    // `Mob` with no source: the mob_griefing rule alone decides whether blocks break.
    let blast = level.explode(
        host,
        None,
        at,
        BLAST,
        false,
        ExplosionInteraction::Mob,
        ExplosionSettings::default(),
    );
    if let Err(error) = blast {
        log::error!("alumentum did not explode at {at:?}: {error:?}");
    }
    true
}

/// `entity_tick_pre`. True cancels the engine's tick of the entity.
pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) -> bool {
    let shard = event.kind == FROST_SHARD;
    if !shard && event.kind != ALUMENTUM {
        return false;
    }
    let (Some(level), Some(entity)) = (host.level(event.dimension), host.entity(event.entity))
    else {
        return false;
    };
    let Some(at) = entity.position(&*host) else {
        return false;
    };
    if shard {
        shard_tick(host, level, entity, at)
    } else {
        false
    }
}

// The shard.

fn shard_tick(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, at: [f64; 3]) -> bool {
    let holder = Holder::Entity(entity.id());
    let found = SHARD.get_existing(host, holder).ok().flatten();
    let mut shard = found.unwrap_or_default();
    let (alive, still) = if shard.on.is_some() {
        (lie(host, level, entity, &mut shard), true)
    } else {
        (fly(host, level, entity, &mut shard, at), false)
    };
    let froze = freeze(host, level, at);
    if froze || !alive {
        entity.discard(host);
        return true;
    }
    if let Err(error) = SHARD.set(host, holder, shard) {
        log::error!("a frost shard's data was not saved: {error:?}");
    }
    still
}

/// A tick at rest: gone after 200 of them, loose again once the block under it changes.
fn lie(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, shard: &mut Shard) -> bool {
    let Some((pos, state)) = &shard.on else {
        return true;
    };
    let stays = state_name(host, level, *pos) == *state;
    let loose = if stays {
        [0.0; 3]
    } else {
        loosened(shard.left, draws(host, level))
    };
    let (v, floats) = grounded(stays, loose);
    entity.set_velocity(host, v);
    entity.set_no_gravity(host, floats);
    if stays {
        shard.rest += 1;
        return shard.rest < REST_TICKS;
    }
    let _ = LYING.remove(host, Holder::Entity(entity.id()));
    if let Some(at) = entity.position(&*host) {
        at_rest::tell(host, level, entity, at, None);
    }
    shard.on = None;
    shard.rest = 0;
    shard.air = 0;
    shard.flown = false;
    true
}

/// A tick in the air. False when the shard is spent.
fn fly(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    shard: &mut Shard,
    at: [f64; 3],
) -> bool {
    let wet = entity.is_in_water(&*host).unwrap_or(false);
    let mut v = entity.velocity(&*host).unwrap_or_default();
    if shard.flown {
        v = slowed(v, wet);
    }
    shard.flown = true;
    shard.air += 1;
    if wet {
        bubbles(host, level, at, v);
    }

    let clip = level.clip(&*host, at, add(at, v), ClipBlock::Collider, ClipFluid::None);
    let wall = clip.filter(|hit| !hit.miss);
    let end = wall.as_ref().map_or(add(at, v), |hit| hit.location);
    let mut alive = true;
    if let Some(victim) = first_hit(host, level, entity, shard.air, at, end) {
        alive = strike(host, level, entity, victim, shard, &mut v, at);
    } else if let Some(hit) = wall {
        v = meet_block(host, level, entity, shard, &hit, v, at);
        if shard.on.is_some() {
            let way = std::array::from_fn(|i| hit.location[i] - at[i]);
            shard.left = slowed(way, wet);
        }
    }
    entity.set_velocity(host, for_engine(v, wet));
    alive
}

/// The nearest creature or thing that stops it between `from` and `to`.
fn first_hit(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shard: EntityRef,
    air: i32,
    from: [f64; 3],
    to: [f64; 3],
) -> Option<EntityRef> {
    let shot = host.projectile(shard);
    let owner = shot.and_then(|shot| shot.owner(&*host));
    let hits = level.ray_trace_entities(&*host, from, to, 0.3, Some(shard))?;
    hits.into_iter().map(|hit| hit.entity).find(|&entity| {
        let safe = owner == Some(entity) && air < OWNER_SAFE_TICKS;
        !safe && can_be_hit(host, entity)
    })
}

fn can_be_hit(host: &dyn ServerHost, entity: EntityRef) -> bool {
    if host.living(entity).is_some() {
        return entity.is_alive(host).unwrap_or(false);
    }
    stops_a_shard(&kind_of(host, entity))
}

fn kind_of(host: &dyn ServerHost, entity: EntityRef) -> String {
    entity
        .kind(host)
        .map(|kind| kind.id(host))
        .unwrap_or_default()
}

/// Hurts `victim`. False when the shard is spent on it; one it cannot hurt throws it back.
fn strike(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    victim: EntityRef,
    shard: &mut Shard,
    v: &mut [f64; 3],
    at: [f64; 3],
) -> bool {
    let kind = kind_of(host, victim);
    let amount = hit_damage(length(*v), shard.damage, fears_frost(&kind));
    let shot = host.projectile(entity);
    let owner = shot.and_then(|shot| shot.owner(&*host));
    let causing = owner.or(Some(entity));
    let hurt = if kind == FIREBALL {
        send_back(host, victim, causing)
    } else {
        victim.hurt(host, "minecraft:thrown", amount, Some(entity), causing) == Some(true)
    };
    if !hurt {
        *v = v.map(|c| c * -0.1);
        shard.air = 0;
        return true;
    }
    if let (Some(owner), Some(living)) = (owner, host.living(victim)) {
        prick(host, level, owner, living);
        tell_of_hit(host, owner, living);
    }
    let [draw] = draws(host, level);
    let pitch = hit_pitch(draw);
    let source = SoundSource::Neutral;
    level.play_sound(
        host,
        "minecraft:entity.generic.hurt",
        at,
        source,
        1.0,
        pitch,
    );
    // An enderman does not stop it, as in the original.
    kind == "minecraft:enderman"
}

/// A fireball flies where `by` looks, and is theirs from now on. The engine's own damage does not reach it.
fn send_back(host: &mut dyn ServerHost, fireball: EntityRef, by: Option<EntityRef>) -> bool {
    let Some(fireball) = host.projectile(fireball) else {
        return false;
    };
    fireball.deflect(host, Deflection::AimDeflect, by, by, true, [1.0; 3])
}

/// The Thorns on the armour of `victim` answers `shooter`. The engine leaves this to the projectile.
fn prick(host: &mut dyn ServerHost, level: LevelRef, shooter: EntityRef, victim: LivingRef) {
    let worn = ARMOUR.map(|slot| {
        let thorns = victim.enchantment_level(&*host, slot, "minecraft:thorns");
        (slot, thorns.unwrap_or(0))
    });
    let Some((piece, _)) = worn.into_iter().find(|(_, thorns)| *thorns > 0) else {
        return;
    };
    let most = worn.into_iter().map(|(_, thorns)| thorns).max();
    let answer = thorns_damage(most.unwrap_or(0), draws(host, level));
    if let Some(amount) = answer {
        let by = Some(victim.entity());
        shooter.hurt(host, "minecraft:thorns", amount, by, by);
        if let Some(at) = shooter.position(&*host) {
            let source = SoundSource::Players;
            level.play_sound(host, "minecraft:enchant.thorns.hit", at, source, 0.5, 1.0);
        }
    }
    victim.hurt_and_break(host, piece, if answer.is_some() { 3 } else { 1 });
}

/// A player hears that their shard hit another player, as with an arrow.
fn tell_of_hit(host: &mut dyn ServerHost, shooter: EntityRef, victim: LivingRef) {
    if victim.entity() == shooter || victim.player(&*host).is_none() {
        return;
    }
    let shooter = host
        .living(shooter)
        .and_then(|living| living.player(&*host));
    if let Some(shooter) = shooter {
        let source = SoundSource::Players;
        shooter.play_sound(
            host,
            "minecraft:entity.arrow.hit_player",
            source,
            0.18,
            0.45,
        );
    }
}

/// Bounces off a block or comes to rest on it, and breaks it if it is weak. The step to take this tick.
fn meet_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    shard: &mut Shard,
    hit: &ClipHit,
    v: [f64; 3],
    at: [f64; 3],
) -> [f64; 3] {
    let face = normal(hit.face);
    let pos = hit.block;
    let step = if settles(face, v) {
        shard.on = Some((pos, state_name(host, level, pos)));
        shard.rest = 0;
        let step = landing(at, hit.location);
        let before = entity.rotation(&*host).unwrap_or_default();
        let lying = Rest {
            since: level.game_time(&*host).unwrap_or(0),
            at: add(at, step),
            turn: at_rest::turned(before, step),
        };
        if let Err(error) = LYING.set(host, Holder::Entity(entity.id()), lying) {
            log::error!("a frost shard's rest was not kept: {error:?}");
        }
        at_rest::tell(host, level, entity, at, Some(lying));
        step
    } else {
        shard.air = 0;
        bounce(face, v, spreads(host, level))
    };
    let Some(state) = level.block_state(&*host, pos) else {
        return step;
    };
    let hardness = host.block_states().destroy_speed(state);
    let sound = host.block_states().sound(state);
    if hardness.is_some_and(breaks) {
        if let Err(error) = level.destroy_block(host, pos, true, None, false) {
            log::error!("a frost shard did not break the block at {pos:?}: {error:?}");
        }
    } else if let Some(sound) = sound {
        let [draw] = draws(host, level);
        let pitch = hit_pitch(draw);
        level.play_sound(
            host,
            &sound.break_sound,
            at,
            SoundSource::Neutral,
            1.0,
            pitch,
        );
    }
    step
}

fn state_name(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    let state = level.block_state(host, pos);
    state
        .and_then(|state| host.block_state_string(state))
        .unwrap_or_default()
}

/// The water at `pos`, also in a waterlogged block.
fn water(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Water> {
    let fluid = level.fluid_state(host, pos)?;
    let id = fluid.fluid.id(host);
    host.fluid_is_same(&id, "minecraft:water").then_some(Water {
        amount: fluid.amount,
        falling: fluid.falling,
        source: fluid.source,
    })
}

/// Whether the water at `pos` flows on no more.
fn stands(host: &dyn ServerHost, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    let Some(own) = water(host, level, [x, y, z]) else {
        return false;
    };
    let above = water(host, level, [x, y + 1, z]).is_some();
    let sides = [[x - 1, y, z], [x + 1, y, z], [x, y, z - 1], [x, y, z + 1]];
    let sides = sides.map(|pos| water(host, level, pos).map_or(0, |water| water.amount));
    is_still(own, above, sides)
}

/// Turns the still water at `at` to ice.
fn freeze(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    let pos = cell(at);
    // A waterlogged block is another block.
    let name = level.block(&*host, pos).map(|block| block.id(&*host));
    if name.as_deref() != Some("minecraft:water") || !stands(&*host, level, pos) {
        return false;
    }
    let ice = [("Name".into(), Tag::String("minecraft:ice".into()))].into();
    let Some(ice) = host.block_state_from_nbt(&ice) else {
        return false;
    };
    bubbles(host, level, at, [0.0; 3]);
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block(host, pos, ice, flags).unwrap_or(false)
}

// Particles.

/// How far around the viewer the trails are made: the engine shows no particle beyond 32 blocks.
const TRAIL_RANGE: f64 = 33.0;

/// `client_tick_post`: the trails of the alumentum, of the shards in the air and of following items. The original's client makes
/// them too, so their number follows its own particle setting.
pub fn client_tick(host: &mut dyn ClientHost) {
    static LAST: Mutex<Option<i64>> = Mutex::new(None);
    let viewer = host.local_player().map(|player| player.entity());
    let Some((level, eye)) = viewer.and_then(|v| Some((v.level(host)?, v.position(host)?))) else {
        shard_fade::forget();
        at_rest::forget();
        return;
    };
    // Nothing moves while the game is paused.
    let now = level.game_time(host);
    let last = std::mem::replace(
        &mut *LAST.lock().unwrap_or_else(PoisonError::into_inner),
        now,
    );
    if last == now {
        return;
    }
    let from = eye.map(|v| v - TRAIL_RANGE);
    let to = eye.map(|v| v + TRAIL_RANGE);
    for entity in level.entities_in(host, from, to).unwrap_or_default() {
        let Some(kind) = entity.kind(host).map(|kind| kind.id(host)) else {
            continue;
        };
        let Some(at) = entity.position(host) else {
            continue;
        };
        if kind == ALUMENTUM {
            let v = entity.velocity(host).unwrap_or_default();
            alumentum_trail(host, at, v);
        } else if kind == special_items::FOLLOWING_ITEM {
            special_items::trail(host, entity, at);
        } else if kind == FROST_SHARD {
            let turn = entity.rotation(host).unwrap_or_default();
            at_rest::watch(
                host,
                entity,
                &LYING,
                |hit, step| settles(normal(hit.face), step),
                |_| turn.map(f64::from),
            );
            if matches!(at_rest::of(host, entity, &LYING), Ok(Some(_))) {
                shard_fade::prepare(host);
            } else {
                let [x, y, z] = particles::draws().map(|draw| f64::from(draw) * 0.2);
                let from = add(at, [x - 0.1, y, z - 0.1]);
                particle_light::sparkle(host, from, 0.3, WHITE, 0.005);
            }
        }
    }
}

/// Up to `reach` off `at` on each axis, more often near it.
pub fn around(at: [f64; 3], reach: f64) -> [f64; 3] {
    let d: [f32; 6] = particles::draws();
    std::array::from_fn(|i| at[i] + f64::from(d[2 * i] - d[2 * i + 1]) * reach)
}

/// Three times a tick: a black wisp at the alumentum, one half a step behind, and a white sparkle.
fn alumentum_trail(host: &mut dyn ClientHost, at: [f64; 3], v: [f64; 3]) {
    let behind = add(at, v.map(|c| c * -0.5));
    for _ in 0..3 {
        for from in [at, behind] {
            let from = around(from, 0.3);
            particle_light::wisp(host, from, None, 0.3, BLACK, Swell::Shrinks, 0.02);
        }
        particle_light::sparkle(host, around(at, 0.1), SPARKLE_SIZE, WHITE, 0.0);
    }
}

fn bubbles(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], v: [f64; 3]) {
    let Some(ty) = BUBBLE.get() else { return };
    let from = add(at, v.map(|c| c * -0.25));
    let options = ParticleOptions::simple(*ty);
    level.send_particles(host, &options, None, from, [0.0; 3], 0.0, 4);
}

// Drawing.

const TEXTURE: &str = "thaumrust_3:entity/frostshard";

/// `register_entity_renderers`: the alumentum shows only its particles, the shard its two crystals.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(ALUMENTUM.into(), Arc::new(Unseen));
    event
        .renderers
        .register(FROST_SHARD.into(), Arc::new(Crystals));
}

/// `register_entity_render_state_modifiers`: tells the shard's renderer where it lies and since when.
pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    event
        .modifiers
        .register(FROST_SHARD.into(), Arc::new(Sinking));
}

struct Unseen;

impl EntityRenderer for Unseen {
    fn submit(
        &self,
        _entity: &EntityRenderState,
        _draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        Ok(())
    }
}

struct Sinking;

impl EntityRenderStateModifier for Sinking {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(lying) = at_rest::of(host, entity, &LYING)? {
            lying.show(host, entity, values);
        }
        Ok(())
    }
}

struct Crystals;

impl EntityRenderer for Crystals {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let lain = at_rest::lain(entity, draw).unwrap_or(0.0);
        let [yaw, pitch] = at_rest::turn(entity);
        let [first, second] = crystal_sizes(entity.id);
        let faded = shard_fade::faded(shown(lain));
        at_rest::draw_at_rest(entity, draw);
        draw.translate([0.0, -0.1 - sunk(lain), 0.0]);
        draw.rotate_about([0.0, 1.0, 0.0], yaw, [0.0; 3]);
        draw.rotate_about([0.0, 0.0, 1.0], pitch, [0.0; 3]);
        crystal(draw, first, faded);
        draw.rotate_about([0.0, 1.0, 0.0], 45.0, [0.0; 3]);
        crystal(draw, second, faded);
        Ok(())
    }
}

/// The faces of `ModelCrystal`'s box on its 64 by 32 texture, in texels of 16 a side: down, up, north, south,
/// west, east. The original draws the model without turning it over, so its sides stand on their heads.
const FACES: [[f32; 4]; 6] = [
    [4.0, 0.0, 8.0, 8.0],
    [8.0, 8.0, 12.0, 0.0],
    [8.0, 16.0, 4.0, 8.0],
    [16.0, 16.0, 12.0, 8.0],
    [4.0, 16.0, 0.0, 8.0],
    [12.0, 16.0, 8.0, 8.0],
];

/// `ModelCrystal`: a block-sized box standing on a corner, two blocks up.
fn crystal(
    draw: &mut dyn BlockEntityDrawContext,
    size: [f32; 3],
    faded: Option<shard_fade::Faded>,
) {
    let tilt = std::f32::consts::FRAC_1_SQRT_2.to_degrees();
    draw.push();
    draw.scale(size);
    draw.translate([0.0, 2.0, 0.0]);
    draw.rotate_about([0.0, 0.0, 1.0], tilt, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], tilt, [0.0; 3]);
    if let Some(faded) = faded {
        faded.cube(draw, [-1.0, -1.0, 0.0], [0.0, 0.0, 1.0], &FACES);
    } else {
        let faces = FACES.map(|uv| Some(CubeFace::new(TEXTURE).with_uv(uv)));
        draw.cube([-16.0, -16.0, 0.0], [0.0, 0.0, 16.0], faces, 0xFF_FFFF);
    }
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-9)
    }

    #[test]
    fn alumentum_explodes_in_the_air_before_the_wall() {
        let (began, hit) = ([3.5, 65.2, 1032.45], [3.5, 65.2, 1033.0]);
        let wall = [3, 65, 1033];
        assert_eq!(cell(hit), wall);
        let at = blast_place(Some(began), hit);
        assert_eq!(at, began);
        assert_ne!(cell(at), wall);
        assert_eq!(blast_place(None, hit), hit);
    }

    #[test]
    fn a_shard_hurts_for_its_speed_times_its_damage_rounded_up() {
        assert_eq!(hit_damage(1.5, 1.0, false), 2.0);
        assert_eq!(hit_damage(1.5, 3.0, false), 5.0);
        assert_eq!(hit_damage(0.8, 1.0, false), 1.0);
    }

    #[test]
    fn what_fears_frost_takes_twice_the_damage_squared_at_any_speed() {
        assert_eq!(hit_damage(0.8, 1.0, true), 2.0);
        assert_eq!(hit_damage(9.0, 1.0, true), 2.0);
        assert_eq!(hit_damage(1.5, 3.0, true), 18.0);
        assert!(fears_frost("minecraft:blaze") && fears_frost("thaumrust_3:firebat"));
        assert!(fears_frost("minecraft:enderman") && !fears_frost("minecraft:iron_golem"));
    }

    #[test]
    fn a_shard_breaks_glass_and_leaves_but_not_wool_or_bedrock() {
        assert!(breaks(0.3) && breaks(0.2) && breaks(0.0) && breaks(0.33));
        assert!(!breaks(0.5) && !breaks(0.8) && !breaks(1.5) && !breaks(-1.0));
    }

    #[test]
    fn a_shard_rests_on_a_floor_and_leaves_a_wall_at_a_tenth() {
        let v = [0.4, -0.2, 1.5];
        assert!(settles([0, 1, 0], v));
        assert!(!settles([0, 0, -1], v));
        assert!(settles([0, 0, -1], [0.05, -0.05, 0.09]));
        assert!(close(bounce([0, 0, -1], v, [0.0; 3]), [0.0, 0.0, -0.15]));
        assert!(close(bounce([0, 0, -1], v, [1.0; 3]), [0.0, 0.0, -0.3]));
    }

    #[test]
    fn the_engine_moves_a_shard_by_the_step_it_was_given() {
        for (wet, drag) in [(false, ENGINE_DRAG), (true, ENGINE_WATER_DRAG)] {
            let step = [0.3, -0.7, 1.5];
            let [x, y, z] = for_engine(step, wet);
            let moved = [x * drag, (y - ENGINE_GRAVITY) * drag, z * drag];
            assert!(close(moved, step));
        }
    }

    #[test]
    fn a_shard_slows_and_falls_between_steps() {
        assert!(close(slowed([1.0, 1.0, 0.0], false), [0.99, 0.94, 0.0]));
        assert!(close(slowed([1.0, 1.0, 0.0], true), [0.1, 0.05, 0.0]));
    }

    #[test]
    fn a_wand_shoots_at_one_and_a_half_times_its_speed() {
        assert_eq!(shard_speed(0), 1.5);
        assert_eq!(shard_speed(2), 3.0);
    }

    #[test]
    fn a_throw_has_its_speed_and_a_dispenser_aims_a_little_up() {
        let south = throw(dispenser_aim([0, 0, 1]), [0.0; 3], 6.0, 1.1);
        assert!((length(south) - 1.1).abs() < 1.0e-9);
        assert!((south[1] / south[2] - 0.1).abs() < 1.0e-9);
        let down = throw(dispenser_aim([0, -1, 0]), [0.0; 3], 6.0, 1.1);
        assert!(close(down, [0.0, -1.1, 0.0]));
        let up = throw(dispenser_aim([0, 1, 0]), [0.0; 3], 6.0, 1.1);
        assert!(close(up, [0.0, 1.1, 0.0]));
        assert_eq!(throw([0.0; 3], [1.0; 3], 1.0, 1.0), [0.0; 3]);
    }

    #[test]
    fn the_throwing_sound_is_the_bows_between_a_third_and_a_half_pitch() {
        assert_eq!(throw_pitch(0.0), 0.5);
        assert!((throw_pitch(1.0) - 0.4 / 1.2).abs() < 1.0e-6);
        assert!((hit_pitch(0.5) - 1.2).abs() < 1.0e-6);
    }

    #[test]
    fn a_lying_shard_sinks_a_fifth_of_a_block_in_200_ticks() {
        assert_eq!(sunk(0.0), 0.0);
        assert!((sunk(100.0) - 0.1).abs() < 1.0e-6);
        assert!((sunk(500.0) - 0.2).abs() < 1.0e-6);
    }

    #[test]
    fn a_lying_shard_fades_from_50_ticks_to_200() {
        assert_eq!(shown(0.0), 1.0);
        assert_eq!(shown(50.0), 1.0);
        assert!((shown(125.0) - 0.5).abs() < 1.0e-6);
        assert_eq!(shown(200.0), 0.0);
        assert_eq!(shown(300.0), 0.0);
    }

    #[test]
    fn a_loose_shard_keeps_up_to_a_fifth_of_its_speed() {
        assert_eq!(loosened([1.0, -2.0, 3.0], [0.0; 3]), [0.0; 3]);
        assert!(close(
            loosened([1.0, -2.0, 3.0], [1.0, 0.5, 1.0]),
            [0.2, -0.2, 0.6]
        ));
    }

    #[test]
    fn a_shard_hits_what_a_player_can_hit() {
        for kind in [
            "oak_chest_boat",
            "tnt_minecart",
            "end_crystal",
            "glow_item_frame",
            "item_frame",
            "painting",
            "fireball",
            "tnt",
            "falling_block",
        ] {
            assert!(stops_a_shard(&format!("minecraft:{kind}")), "{kind}");
        }
        for kind in ["item", "arrow", "small_fireball", "experience_orb"] {
            assert!(!stops_a_shard(&format!("minecraft:{kind}")), "{kind}");
        }
    }

    #[test]
    fn thorns_answers_more_often_with_its_level_for_one_to_four() {
        assert_eq!(thorns_damage(0, [0.0, 0.0]), None);
        assert_eq!(thorns_damage(1, [0.16, 0.0]), None);
        assert_eq!(thorns_damage(3, [0.44, 0.0]), Some(1.0));
        assert_eq!(thorns_damage(3, [0.0, 0.99]), Some(4.0));
        assert_eq!(thorns_damage(15, [0.99, 0.0]), Some(5.0));
    }

    #[test]
    fn water_is_still_when_what_feeds_it_holds_its_height() {
        let flowing = |amount| Water {
            amount,
            falling: false,
            source: false,
        };
        let source = Water {
            source: true,
            ..flowing(8)
        };
        let fall = Water {
            falling: true,
            ..flowing(8)
        };
        assert!(is_still(source, false, [0; 4]));
        // Beside a source, and at the end of a stream.
        assert!(is_still(flowing(7), false, [8, 0, 6, 0]));
        assert!(is_still(flowing(1), false, [2, 0, 0, 0]));
        // It rises, or it runs dry.
        assert!(!is_still(flowing(5), false, [8, 0, 0, 0]));
        assert!(!is_still(flowing(7), false, [6, 0, 0, 0]));
        assert!(!is_still(flowing(1), false, [1, 0, 0, 0]));
        assert!(!is_still(flowing(7), true, [8, 0, 0, 0]));
        // A waterfall stands as long as it is fed from above.
        assert!(is_still(fall, true, [0; 4]));
        assert!(!is_still(fall, false, [8, 0, 0, 0]));
    }

    #[test]
    fn a_shards_crystals_keep_their_sizes() {
        let sizes = crystal_sizes(42);
        assert_eq!(sizes, crystal_sizes(42));
        assert_ne!(sizes[0], sizes[1]);
        assert!(sizes.iter().flatten().all(|s| (0.1..0.2).contains(s)));
    }

    #[test]
    fn a_shard_at_rest_has_no_speed_or_gravity_until_its_block_is_gone() {
        let loose = [0.1, -0.2, 0.0];
        assert_eq!(grounded(true, loose), ([0.0; 3], true));
        assert_eq!(grounded(false, loose), (loose, false));
    }

    #[test]
    fn a_shard_saves_and_loads() {
        let shard = Shard {
            damage: 3.0,
            flown: true,
            air: 4,
            on: Some(([1, -2, 3], "minecraft:stone".into())),
            rest: 17,
            left: [0.1, -0.2, 0.3],
        };
        assert_eq!(Shard::load(&shard.save()), shard);
        assert_eq!(Shard::load(&Compound::default()), Shard::default());
    }
}
