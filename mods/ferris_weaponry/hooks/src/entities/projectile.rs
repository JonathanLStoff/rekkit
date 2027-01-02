use super::{cannon, dummy};
use crate::items::flail::hit_by_ball;
use ferris_weaponry::flight::{
    BOX, Fuse, Kind, Landing, SEARCH_GROW, Shot, Side, Step, Surface, TARGET_GROW,
};
use ferris_weaponry::hits::{self, After};
use ferris_weaponry::tether::Tether;
use ferris_weaponry::{MOD_ID, Sound, V3, own_name};
use mod_api::*;
use rekkit_core::util::XorShift64;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const WEAPON: &str = "ferris_weaponry:weapon";

pub const FLYING: &str = "ferris_weaponry:flying";
pub const LANDED: &str = "ferris_weaponry:landed";
pub const ITEM: &str = "ferris_weaponry:item";

const MOST_IN_FLIGHT: usize = 256;
const TOP_SPEED: f64 = 10.0;
const PICKED_UP: &str = "minecraft:entity.item.pickup";

const KINDS: [(Kind, &str); 10] = [
    (Kind::Bullet, "musket_bullet"),
    (Kind::Pellet, "blunder_shot"),
    (Kind::Bolt, "crossbow_bolt"),
    (Kind::Dart, "blowgun_dart"),
    (Kind::Spear, "spear"),
    (Kind::Javelin, "javelin"),
    (Kind::Knife, "knife"),
    (Kind::Flail, "flail"),
    (Kind::Dynamite, "dynamite"),
    (Kind::CannonBall, "cannon_ball"),
];

pub fn entity_id(kind: Kind) -> String {
    let path = KINDS.iter().find(|(k, _)| *k == kind).map_or("", |k| k.1);
    format!("{MOD_ID}:{path}")
}

fn kind_of(id: &str) -> Option<Kind> {
    let name = own_name(id)?;
    KINDS.iter().find(|(_, path)| *path == name).map(|k| k.0)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    pub shot: Shot,

    pub shooter: Option<u128>,

    pub stack: Option<Compound>,

    block: Option<([i32; 3], Compound)>,

    pub fuse: Option<Fuse>,

    pub tether: Tether,

    shown: Option<Shown>,
}

impl Flight {
    pub fn new(shot: Shot) -> Self {
        Self {
            shot,
            shooter: None,
            stack: None,
            block: None,
            fuse: None,
            tether: Tether::default(),
            shown: None,
        }
    }

    pub fn stack(&self, host: &dyn Host) -> Option<ItemStack> {
        ItemStack::from_nbt(host, self.stack.as_ref()?)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Shown {
    flying: bool,
    landed: Option<i64>,
    item: String,
}

fn whole(saved: &Compound, key: &str) -> Option<i32> {
    match saved.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn long(saved: &Compound, key: &str) -> Option<i64> {
    match saved.get(&key.into()) {
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}

fn text(saved: &Compound, key: &str) -> Option<String> {
    match saved.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().ok(),
        _ => None,
    }
}

fn compound(saved: &Compound, key: &str) -> Option<Compound> {
    match saved.get(&key.into()) {
        Some(Tag::Compound(value)) => Some(value.clone()),
        _ => None,
    }
}

fn numbers(values: &[f64]) -> Tag {
    let bits: Vec<i64> = values.iter().map(|v| v.to_bits() as i64).collect();
    Tag::LongArray(bits)
}

fn encode(flight: &Flight) -> Compound {
    let shot = &flight.shot;
    let mut saved = Compound::new();
    let mut put = |key: &str, value: Tag| {
        saved.insert(key.into(), value);
    };
    let kind = entity_id(shot.kind);
    put("kind", Tag::String(kind.as_str().into()));
    let [x, y, z] = shot.pos;
    let [vx, vy, vz] = shot.vel;
    let [ox, oy, oz] = shot.origin;
    let motion = [x, y, z, vx, vy, vz, ox, oy, oz, shot.yaw, shot.pitch];
    put("motion", numbers(&motion));
    let flags = [
        shot.by_player,
        shot.critical,
        shot.stuck,
        shot.been_in_ground,
    ];
    let flags = flags
        .iter()
        .rev()
        .fold(0, |all, &on| all << 1 | i32::from(on));
    put("flags", Tag::Int(flags));
    put("shake", Tag::Int(shot.shake as i32));
    if let Some((pos, state)) = &flight.block {
        put("block_pos", Tag::IntArray((*pos).into()));
        put("block", Tag::Compound(state.clone()));
    }
    if let Some(stack) = &flight.stack {
        put("item", Tag::Compound(stack.clone()));
    }
    if let Some(fuse) = flight.fuse {
        put("fuse", Tag::Int(fuse.ticks as i32));
        put("out", Tag::Int(fuse.out.into()));
    }
    saved
}

fn decode(saved: &Compound) -> Option<Flight> {
    let kind = kind_of(&text(saved, "kind")?)?;
    let Some(Tag::LongArray(bits)) = saved.get(&"motion".into()) else {
        return None;
    };
    let motion: Vec<f64> = bits.iter().map(|&b| f64::from_bits(b as u64)).collect();
    let [x, y, z, vx, vy, vz, ox, oy, oz, yaw, pitch] = motion.try_into().ok()?;
    let flags = whole(saved, "flags")?;
    let on = |bit: i32| flags >> bit & 1 == 1;
    let mut shot = still(kind, [x, y, z], [vx, vy, vz]);
    shot.by_player = on(0);
    shot.critical = on(1);
    shot.stuck = on(2);
    shot.been_in_ground = on(3);
    shot.origin = [ox, oy, oz];
    shot.yaw = yaw;
    shot.pitch = pitch;
    shot.shake = whole(saved, "shake")?.max(0) as u32;
    let mut flight = Flight::new(shot);
    if let (Some(Tag::IntArray(pos)), Some(state)) =
        (saved.get(&"block_pos".into()), compound(saved, "block"))
    {
        flight.block = pos.as_slice().try_into().ok().map(|pos| (pos, state));
    }
    flight.stack = compound(saved, "item");
    flight.fuse = whole(saved, "fuse").map(|ticks| Fuse {
        ticks: ticks.max(0) as u32,
        out: whole(saved, "out") == Some(1),
    });
    Some(flight)
}

fn still(kind: Kind, pos: V3, vel: V3) -> Shot {
    let speed = vel.iter().map(|v| v * v).sum::<f64>().sqrt();
    Shot::launch(kind, false, pos, vel, (speed, 0.0), &mut XorShift64::new(1))
}

static FLIGHT: AttachmentType<Flight> = AttachmentType {
    namespace: MOD_ID,
    name: "flight",
    default: || Flight::new(still(Kind::Bolt, [0.0; 3], [0.0; 3])),
    codec: Some(AttachmentCodec {
        encode: |flight| Ok(encode(flight)),
        decode: |saved| decode(saved).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

static SHOWN: AttachmentType<Shown> = AttachmentType {
    namespace: MOD_ID,
    name: "shown",
    default: Shown::default,
    codec: Some(AttachmentCodec {
        encode: |shown| {
            let mut saved = Compound::new();
            saved.insert("flying".into(), Tag::Int(shown.flying.into()));
            if let Some(landed) = shown.landed {
                saved.insert("landed".into(), Tag::Long(landed));
            }
            saved.insert("item".into(), Tag::String(shown.item.as_str().into()));
            Ok(saved)
        },
        decode: |saved| {
            Ok(Shown {
                flying: whole(saved, "flying") == Some(1),
                landed: long(saved, "landed"),
                item: text(saved, "item").unwrap_or_default(),
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

pub fn flight(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Flight> {
    let holder = Holder::Entity(entity.id());
    FLIGHT.get_existing(host, holder).ok().flatten()
}

pub fn set_flight(host: &mut dyn ServerHost, entity: EntityRef, flight: Flight) -> bool {
    let holder = Holder::Entity(entity.id());
    FLIGHT.set(host, holder, flight).is_ok()
}

pub struct Air<'a> {
    pub host: &'a mut dyn ServerHost,
    pub level: LevelRef,
    pub entity: EntityRef,

    pub shooter: Option<EntityRef>,
    pub in_water: bool,
    pub rng: XorShift64,
}

impl Air<'_> {
    pub fn play(&mut self, sound: Sound, at: V3) {
        let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
        let source = SoundSource::Neutral;
        self.level
            .play_sound(self.host, sound.event, at, source, volume, pitch);
    }

    pub fn puff(&mut self, particle: Puff, at: V3, motion: V3) {
        puff(self.host, self.level, particle, at, motion);
    }
}

pub fn puff(host: &mut dyn ServerHost, level: LevelRef, particle: Puff, at: V3, motion: V3) {
    let Some(key) = lock(&PUFFS).as_ref().map(|keys| keys[particle as usize]) else {
        return;
    };
    let options = ParticleOptions::simple(key);
    level.send_particles(host, &options, None, at, motion, 1.0, 0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Puff {
    Poof,
    Smoke,
    Crit,
    Bubble,
    Flame,
}

static PUFFS: Mutex<Option<[ParticleKey; 5]>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub trait Projectile: Send + Sync + 'static {
    fn carried_damage(&self, _host: &dyn ServerHost, _flight: &Flight) -> u32 {
        0
    }

    fn on_entity_hit(
        &self,
        _air: &mut Air<'_>,
        _flight: &mut Flight,
        _target: EntityRef,
        _taken: bool,
        _after: After,
    ) {
    }

    fn on_ground_hit(&self, _air: &mut Air<'_>, _flight: &mut Flight, _landing: &Landing) {}

    fn end_tick(&self, _air: &mut Air<'_>, _flight: &mut Flight) -> bool {
        true
    }

    fn trail(&self, air: &mut Air<'_>, flight: &Flight, points: &[V3]) {
        let puff = match flight.shot.kind {
            Kind::CannonBall => Puff::Smoke,
            _ => Puff::Poof,
        };
        for &point in points {
            air.puff(puff, point, [0.0; 3]);
        }
    }
}

pub struct Plain;

impl Projectile for Plain {}

struct Part {
    kind: Kind,
    rules: Box<dyn Projectile>,
}

#[mod_api::horizon_part]
impl EntityPart for Part {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity, self.kind, &*self.rules);
    }
}

pub fn attach(r: &mut dyn Registrar, kind: Kind, rules: impl Projectile) {
    let part = Part {
        kind,
        rules: Box::new(rules),
    };
    r.entity_part(&entity_id(kind), part);
}

pub fn register(r: &mut dyn Registrar) {
    let keys = ["poof", "smoke", "crit", "bubble", "flame"];
    let keys = keys.map(|name| r.particle_key(&format!("minecraft:{name}")));
    *lock(&PUFFS) = Some(keys);
}

pub fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    mut flight: Flight,
    shooter: Option<EntityRef>,
) -> Option<EntityRef> {
    flight.shooter = shooter.and_then(|shooter| shooter.uuid(host));
    let shot = &flight.shot;
    let id = entity_id(shot.kind);
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.velocity = shot.vel;
    spawn.rotation = Some([shot.yaw as f32, shot.pitch as f32]);
    let entity = level.spawn_entity(host, &id, shot.pos, &spawn)?;
    tell(host, level, entity, &mut flight);
    if !set_flight(host, entity, flight) {
        log::error!("{id} not shot: its state was refused");
        entity.discard(host);
        return None;
    }
    fly(host, level, entity);
    Some(entity)
}

static IN_FLIGHT: Mutex<Vec<(LevelRef, EntityRef)>> = Mutex::new(Vec::new());

pub fn server_stopped() {
    lock(&IN_FLIGHT).clear();
}

fn fly(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef) {
    let oldest = {
        let mut all = lock(&IN_FLIGHT);
        if all.contains(&(level, entity)) {
            return;
        }
        let full = all.iter().filter(|(at, _)| *at == level).count() >= MOST_IN_FLIGHT;
        let oldest = all.iter().position(|(at, _)| full && *at == level);
        let oldest = oldest.map(|index| all.remove(index).1);
        all.push((level, entity));
        oldest
    };
    if let Some(oldest) = oldest {
        oldest.discard(host);
    }
}

fn no_longer_flies(entity: EntityRef) {
    lock(&IN_FLIGHT).retain(|(_, other)| *other != entity);
}

pub fn remove(host: &mut dyn ServerHost, entity: EntityRef) {
    no_longer_flies(entity);
    entity.discard(host);
}

fn tell(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, flight: &mut Flight) {
    let shot = &flight.shot;
    let before = flight.shown.as_ref();
    let landed = shot.stuck.then(|| {
        let shaken = i64::from(shot.kind.shake().saturating_sub(shot.shake));
        let now = level.game_time(host).unwrap_or(0);
        before.and_then(|b| b.landed).unwrap_or(now - shaken)
    });
    let shown = Shown {
        flying: !shot.stuck && !shot.been_in_ground,
        landed,
        item: flight
            .stack
            .as_ref()
            .and_then(|stack| text(stack, "id"))
            .unwrap_or_default(),
    };
    let holder = Holder::Entity(entity.id());
    if before != Some(&shown) && SHOWN.set(host, holder, shown.clone()).is_ok() {
        flight.shown = Some(shown);
    }
}

fn cell(at: V3) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

pub(super) fn wet(host: &dyn ServerHost, level: LevelRef, [x, y, z]: V3) -> bool {
    let middle = [x, y + BOX / 2.0, z];
    let pos = cell(middle);
    let water = level.fluid_state(host, pos).is_some_and(|state| {
        host.fluid_in_tag(&state.fluid.id(host), "minecraft:water") == Some(true)
    });
    water
        && level.fluid_shape(host, pos).is_some_and(|boxes| {
            let up = middle[1] - f64::from(pos[1]);
            boxes.iter().any(|b| up <= b[4])
        })
}

fn block_now(host: &dyn ServerHost, level: LevelRef, flight: &Flight) -> (bool, bool) {
    let Some((pos, was)) = &flight.block else {
        return (false, false);
    };
    let Some(state) = level.block_state(host, *pos) else {
        return (true, false);
    };
    let same = host.block_state_nbt(state).as_ref() == Some(was);
    let boxes = level.block_shape(host, state, *pos, BlockShapeKind::Collision);
    let at: V3 = std::array::from_fn(|i| flight.shot.pos[i] - f64::from(pos[i]));
    let inside = boxes.unwrap_or_default().iter().any(|b| {
        let [x0, y0, z0, x1, y1, z1] = *b;
        let [x, y, z] = at;
        x > x0 && x < x1 && y > y0 && y < y1 && z > z0 && z < z1
    });
    (same, inside)
}

const IRON: [&str; 13] = [
    "iron_block",
    "gold_block",
    "diamond_block",
    "emerald_block",
    "iron_door",
    "iron_trapdoor",
    "iron_bars",
    "cauldron",
    "brewing_stand",
    "anvil",
    "chipped_anvil",
    "damaged_anvil",
    "hopper",
];

fn surface(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Surface {
    let Some(block) = level.block(host, pos) else {
        return Surface::Other;
    };
    let id = block.id(host);
    if id
        .strip_prefix("minecraft:")
        .is_some_and(|name| IRON.contains(&name))
    {
        Surface::Iron
    } else if host.block_in_tag(block, "minecraft:mineable/pickaxe") == Some(true) {
        Surface::Stone
    } else {
        Surface::Other
    }
}

fn can_be_hit(host: &dyn ServerHost, entity: EntityRef) -> bool {
    if entity.is_alive(host) != Some(true) {
        return false;
    }
    if host.living(entity).is_some() {
        return true;
    }
    let Some(kind) = entity.kind(host).map(|kind| kind.id(host).to_string()) else {
        return false;
    };
    if let Some(own) = own_name(&kind) {
        return matches!(own, "cannon" | "training_dummy");
    }
    let Some(name) = kind.strip_prefix("minecraft:") else {
        return false;
    };
    matches!(
        name,
        "end_crystal" | "tnt" | "falling_block" | "painting" | "fireball"
    ) || ["boat", "raft", "minecart", "item_frame"]
        .iter()
        .any(|end| name.ends_with(end))
}

pub(super) fn met(from: V3, to: V3, [low, high]: [V3; 2]) -> Option<f64> {
    let (mut enter, mut leave) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let way = to[i] - from[i];
        if way == 0.0 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((low[i] - from[i]) / way, (high[i] - from[i]) / way);
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
    }
    let at = if enter >= 0.0 { enter } else { leave };
    (enter <= leave && (0.0..=1.0).contains(&at)).then_some(at)
}

fn target(air: &Air<'_>, shot: &Shot, from: V3, to: V3, reach: V3) -> Option<EntityRef> {
    let host = &*air.host;
    let half = BOX / 2.0;
    let low = [from[0] - half, from[1], from[2] - half];
    let high = [from[0] + half, from[1] + BOX, from[2] + half];
    let way: V3 = std::array::from_fn(|i| reach[i] - from[i]);
    let low = std::array::from_fn(|i| low[i] + way[i].min(0.0) - SEARCH_GROW);
    let high = std::array::from_fn(|i| high[i] + way[i].max(0.0) + SEARCH_GROW);
    let near = air.level.entities_in(host, low, high)?;
    near.into_iter()
        .filter(|&other| other != air.entity)
        .filter(|&other| {
            let own_ball = shot.kind == Kind::CannonBall;
            Some(other) != air.shooter || !own_ball && shot.can_hit_shooter()
        })
        .filter(|&other| can_be_hit(host, other))
        .filter_map(|other| {
            let [low, high] = other.bounding_box(host)?;
            let grown = [low.map(|c| c - TARGET_GROW), high.map(|c| c + TARGET_GROW)];
            Some((met(from, to, grown)?, other))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, other)| other)
}

fn hurt(air: &mut Air<'_>, kind: Kind, target: EntityRef, amount: u32, vel: &mut V3) -> bool {
    let id = target
        .kind(&*air.host)
        .map(|kind| kind.id(&*air.host).to_string());
    match id.as_deref().and_then(own_name) {
        Some("cannon") => return cannon::struck(air.host, target, amount, air.shooter),
        Some("training_dummy") => return dummy::shot(air.host, target, amount, vel),
        _ => {}
    }
    let (source, direct) = match (kind, air.shooter) {
        (Kind::Flail, Some(owner)) => {
            let by = owner
                .kind(&*air.host)
                .map(|kind| kind.id(&*air.host).to_string());
            if by.as_deref() == Some("minecraft:player") {
                ("minecraft:player_attack", owner)
            } else {
                ("minecraft:mob_attack", owner)
            }
        }
        _ => (WEAPON, air.entity),
    };
    let causing = air.shooter.or(Some(air.entity));
    let mut hurt = || target.hurt(air.host, source, amount as f32, Some(direct), causing);
    let taken = if kind == Kind::Flail {
        hit_by_ball(hurt)
    } else {
        hurt()
    };
    taken == Some(true)
}

fn hit_entity(
    air: &mut Air<'_>,
    flight: &mut Flight,
    rules: &dyn Projectile,
    target: EntityRef,
) -> bool {
    let kind = flight.shot.kind;
    let feet = target.position(&*air.host).unwrap_or(flight.shot.pos);
    let carried = rules.carried_damage(&*air.host, flight);
    let amount = hits::damage(&flight.shot, feet, carried);
    let taken = hurt(air, kind, target, amount, &mut flight.shot.vel);
    let mut stack = flight.stack(&*air.host);
    let wear = stack
        .as_ref()
        .and_then(|stack| Some((stack.damage(), air.host.max_damage(stack.item())?)));
    let after = hits::after_hit(&mut flight.shot, taken, wear, &mut air.rng);
    if (taken || kind == Kind::Dynamite)
        && let Some(sound) = hits::hit_sound(kind, &mut air.rng)
    {
        air.play(sound, flight.shot.pos);
    }
    if let (After::Worn(worn), Some(stack)) = (after, &mut stack) {
        stack.set_damage(worn);
        flight.stack = stack.to_nbt(&*air.host);
    }
    rules.on_entity_hit(air, flight, target, taken, after);
    after != After::Gone
}

fn hit_block(
    air: &mut Air<'_>,
    flight: &mut Flight,
    rules: &dyn Projectile,
    hit: &ClipHit,
) -> bool {
    let state = air.level.block_state(&*air.host, hit.block);
    flight.block = state
        .and_then(|state| air.host.block_state_nbt(state))
        .map(|state| (hit.block, state));
    let side = match hit.face {
        BlockFace::Up => Side::Top,
        BlockFace::Down => Side::Bottom,
        BlockFace::North | BlockFace::South => Side::NorthSouth,
        _ => Side::EastWest,
    };
    let surface = surface(&*air.host, air.level, hit.block);
    let shot = &mut flight.shot;
    let landing = shot.hit_ground(hit.location, side, surface, air.in_water, &mut air.rng);
    let sound = match (&landing, shot.kind) {
        (Landing::Ricochet(sound) | Landing::Bounced(sound), _) => Some(*sound),
        (Landing::Stuck, Kind::Bolt | Kind::Dart | Kind::Spear | Kind::Javelin) => {
            hits::hit_sound(shot.kind, &mut air.rng)
        }
        _ => None,
    };
    if let Some(sound) = sound {
        air.play(sound, hit.location);
    }
    rules.on_ground_hit(air, flight, &landing);
    !matches!(landing, Landing::Blast(_))
}

fn fly_on(air: &mut Air<'_>, flight: &mut Flight, rules: &dyn Projectile) -> bool {
    fly(air.host, air.level, air.entity);
    let speed = flight.shot.speed();
    if speed > TOP_SPEED {
        flight.shot.vel = flight.shot.vel.map(|axis| axis * TOP_SPEED / speed);
    }
    let from = flight.shot.pos;
    let reach: V3 = std::array::from_fn(|i| from[i] + flight.shot.vel[i]);
    let block = air
        .level
        .clip(
            &*air.host,
            from,
            reach,
            ClipBlock::Collider,
            ClipFluid::None,
        )
        .filter(|hit| !hit.miss && !hit.world_border);
    let to = block.as_ref().map_or(reach, |hit| hit.location);
    let stays = if let Some(target) = target(air, &flight.shot, from, to, reach) {
        hit_entity(air, flight, rules, target)
    } else if let Some(hit) = &block {
        hit_block(air, flight, rules, hit)
    } else {
        true
    };
    if !stays {
        return false;
    }
    let shot = &mut flight.shot;
    let (pos, [vx, vy, vz]) = (shot.pos, shot.vel);
    if shot.critical {
        for part in [0.0, 0.25] {
            let at = [pos[0] + vx * part, pos[1] + vy * part, pos[2] + vz * part];
            air.puff(Puff::Crit, at, [-vx, 0.2 - vy, -vz]);
        }
    }
    let lives = shot.end_tick(air.in_water);
    if air.in_water {
        let [x, y, z] = shot.pos;
        for _ in 0..4 {
            let behind = [x - vx * 0.25, y - vy * 0.25, z - vz * 0.25];
            air.puff(Puff::Bubble, behind, [vx, vy, vz]);
        }
    }
    lives
}

fn has_room(host: &dyn ServerHost, player: PlayerRef, stack: &ItemStack) -> bool {
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    let main: Vec<_> = slots.iter().filter(|(slot, _)| *slot < 36).collect();
    let most = host.max_stack_size(stack.item()).unwrap_or(1);
    main.len() < 36
        || main
            .iter()
            .any(|(_, held)| held.is_stackable_with(stack) && held.count() + stack.count() <= most)
}

fn picked_up(air: &mut Air<'_>, flight: &Flight) -> bool {
    if !flight.shot.can_be_picked_up() {
        return false;
    }
    let Some(stack) = flight.stack(&*air.host) else {
        return false;
    };
    let [x, y, z] = flight.shot.pos;
    let reach = BOX / 2.0 + 1.0;
    let low = [x - reach, y, z - reach];
    let high = [x + reach, y + BOX, z + reach];
    let near = air.level.entities_in(&*air.host, low, high);
    for entity in near.unwrap_or_default() {
        let host = &*air.host;
        let player = entity.known_uuid(host).and_then(|uuid| host.player(uuid));
        let Some(player) = player.filter(|_| entity.is_alive(host) == Some(true)) else {
            continue;
        };
        if player.is_spectator(host) == Some(false)
            && has_room(host, player, &stack)
            && player.give_stack(air.host, stack.clone()).is_ok()
        {
            let pop = Sound {
                event: PICKED_UP,
                volume: 0.2,
                pitch: ((air.rng.unit() - air.rng.unit()) * 0.7 + 1.0) * 2.0,
            };
            air.play(pop, flight.shot.pos);
            return true;
        }
    }
    false
}

fn place(air: &mut Air<'_>, shot: &Shot, from: V3) {
    let (host, entity) = (&mut *air.host, air.entity);
    let way: V3 = std::array::from_fn(|i| shot.pos[i] - from[i]);

    if way != [0.0; 3] {
        if entity.no_physics(host) != Some(true) {
            entity.set_no_physics(host, true);
        }
        if entity
            .displace(host, way, MoveCause::SelfMovement)
            .is_none()
        {
            entity.teleport_to(host, shot.pos, None);
        }
    }
    entity.set_rotation(host, shot.yaw as f32, shot.pitch as f32);
    let vel = if shot.stuck { [0.0; 3] } else { shot.vel };
    entity.set_velocity(host, vel);
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef, kind: Kind, rules: &dyn Projectile) {
    let (Some(level), Some(pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let vel = entity
        .velocity(host)
        .filter(|v| v.iter().all(|c| c.is_finite()));
    let state = FLIGHT.get_existing(host, Holder::Entity(entity.id()));
    let mut flight = match state {
        Ok(Some(flight)) => flight,

        Ok(None) => Flight::new(still(kind, pos, vel.unwrap_or_default())),
        Err(error) => {
            log::error!(
                "{} at {pos:?} removed, its state is lost: {error:?}",
                entity_id(kind)
            );
            remove(host, entity);
            return;
        }
    };

    if matches!(kind, Kind::Spear | Kind::Knife) && flight.stack.is_none() {
        remove(host, entity);
        return;
    }
    flight.shot.pos = pos;
    if !flight.shot.stuck
        && let Some(vel) = vel
    {
        flight.shot.vel = vel;
    }
    let seed = level.with_random(host, |random| random.next_double().to_bits());
    let mut air = Air {
        in_water: wet(host, level, pos),
        shooter: flight
            .shooter
            .and_then(|uuid| level.entity_by_uuid(host, EntityUuid(uuid)))
            .filter(|shooter| shooter.is_alive(host) == Some(true)),
        rng: XorShift64::new(seed.unwrap_or_default()),
        host,
        level,
        entity,
    };
    if one_tick(&mut air, &mut flight, rules) {
        place(&mut air, &flight.shot, pos);
        tell(air.host, level, entity, &mut flight);

        set_flight(air.host, entity, flight);
    } else {
        remove(air.host, entity);
    }
}

fn one_tick(air: &mut Air<'_>, flight: &mut Flight, rules: &dyn Projectile) -> bool {
    let (same, inside) = block_now(&*air.host, air.level, flight);
    let stays = match flight.shot.begin_tick(same, inside, &mut air.rng) {
        Step::Fly => fly_on(air, flight, rules),
        Step::Rest => {
            no_longer_flies(air.entity);
            !picked_up(air, flight)
        }
        Step::Loose => {
            flight.block = None;
            true
        }
        Step::Gone => false,
    };
    if !stays {
        return false;
    }
    if let Some(sound) = flight.shot.spin(&mut air.rng) {
        air.play(sound, flight.shot.pos);
    }
    let points = flight.shot.trail();
    rules.trail(air, flight, &points);
    rules.end_tick(air, flight)
}

pub fn see(host: &dyn ClientHost, seen: &mut HashMap<u32, EntityRenderStateValues>) {
    let Ok(all) = host.query(&SHOWN) else {
        return;
    };
    for row in all.iter().flatten() {
        if let AttachmentHolder::Entity(entity) = row.holder {
            let values = seen.entry(entity.id()).or_default();
            values.set(FLYING, Tag::Byte(row.value.flying.into()));
            values.set(ITEM, Tag::String(row.value.item.as_str().into()));
            if let Some(landed) = row.value.landed {
                values.set(LANDED, Tag::Long(landed));
            }
        }
    }
}
