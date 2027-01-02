use super::projectile::{self, Puff};
use super::{cannon_ball, dummy, seat};
use crate::items::allowed;
use ferris_weaponry::cannon::{
    Cannon, Drop, Fall, LIGHTNING_DAMAGE, Load, SHOT_DAMAGE, snow_cells,
};
use ferris_weaponry::dispense::Dispense;
use ferris_weaponry::flight::{Kind, TARGET_GROW};
use ferris_weaponry::{MOD_ID, V3, length, look, own_name};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::game::Game;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

pub const CANNON: &str = "ferris_weaponry:cannon";
pub const CANNON_BALL: &str = "ferris_weaponry:cannon_ball";
pub const GUNPOWDER: &str = "minecraft:gunpowder";
pub const LOOK: &str = "ferris_weaponry:cannon_look";

const EMPTY: i32 = -1;
const LOADED: i32 = -2;
const VOID_DEPTH: f64 = 64.0;
const SMOKES: usize = 10;
const SMOKE_AHEAD: f64 = 0.85;
const KICK: f32 = 10.0;
const TRIDENT_DAMAGE: u32 = 8;
const ARROW_REACH: f64 = 5.0;
const SPENT: &str = "balkons_weaponmod_spent";
const RAISED: f32 = -20.0;

static STATE: AttachmentType<Cannon> = AttachmentType {
    namespace: MOD_ID,
    name: "cannon",
    default: Cannon::default,
    codec: Some(AttachmentCodec {
        encode: |cannon| {
            let load = match cannon.load {
                Load::Empty => EMPTY,
                Load::Loaded => LOADED,
                Load::Loading(left) => left as i32,
            };
            let mut saved = Compound::new();
            saved.insert("load".into(), Tag::Int(load));
            saved.insert("powered".into(), Tag::Byte(cannon.powered.into()));
            Ok(saved)
        },
        decode: |saved| {
            let load = match saved.get(&"load".into()) {
                Some(Tag::Int(LOADED)) => Load::Loaded,
                Some(Tag::Int(left)) if *left >= 0 => Load::Loading(*left as u32),
                _ => Load::Empty,
            };
            let powered = matches!(saved.get(&"powered".into()), Some(Tag::Byte(on)) if *on != 0);
            Ok(Cannon {
                load,
                powered,
                ..Cannon::default()
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub powered: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub was: [f32; 2],
    pub hit_at: i64,
    pub rock_side: i32,
    pub damage: u32,
}

impl Look {
    fn encode(&self) -> Compound {
        let mut saved = Compound::new();
        let all = vec![
            self.powered.into(),
            self.yaw.to_bits().into(),
            self.pitch.to_bits().into(),
            self.was[0].to_bits().into(),
            self.was[1].to_bits().into(),
            self.hit_at,
            self.rock_side.into(),
            self.damage.into(),
        ];
        saved.insert("look".into(), Tag::LongArray(all));
        saved
    }

    fn decode(saved: &Compound) -> Option<Self> {
        let Some(Tag::LongArray(all)) = saved.get(&"look".into()) else {
            return None;
        };
        let &[
            powered,
            yaw,
            pitch,
            was_yaw,
            was_pitch,
            hit_at,
            rock_side,
            damage,
        ] = all.as_slice()
        else {
            return None;
        };
        Some(Self {
            powered: powered != 0,
            yaw: f32::from_bits(yaw as u32),
            pitch: f32::from_bits(pitch as u32),
            was: [was_yaw, was_pitch].map(|bits| f32::from_bits(bits as u32)),
            hit_at,
            rock_side: rock_side as i32,
            damage: damage as u32,
        })
    }

    pub fn of(values: &EntityRenderStateValues) -> Option<Self> {
        match values.get(LOOK) {
            Some(Tag::Compound(saved)) => Self::decode(saved),
            _ => None,
        }
    }

    pub fn turned(&self, partial: f32) -> (f32, f32) {
        let [yaw, pitch] = self.was;
        (
            yaw + round(yaw, self.yaw) * partial,
            pitch + (self.pitch - pitch) * partial,
        )
    }
}

fn round(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

fn follow([yaw, pitch]: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let left = [round(yaw, to[0]), to[1] - pitch];
    if left.iter().all(|left| left.abs() < 0.1) {
        return to;
    }
    [yaw + left[0] / 2.0, pitch + left[1] / 2.0]
}

static SHOWN: AttachmentType<Look> = AttachmentType {
    namespace: MOD_ID,
    name: "cannon_look",
    default: Look::default,
    codec: Some(AttachmentCodec {
        encode: |look| Ok(look.encode()),
        decode: |saved| Look::decode(saved).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: true,
};

pub fn see(host: &dyn ClientHost, seen: &mut HashMap<u32, EntityRenderStateValues>) {
    let Ok(all) = host.query(&SHOWN) else {
        return;
    };
    for row in all.iter().flatten() {
        if let AttachmentHolder::Entity(entity) = row.holder {
            let values = seen.entry(entity.id()).or_default();
            values.set(LOOK, Tag::Compound(row.value.encode()));
        }
    }
}

struct Body;

#[mod_api::horizon_part]
impl EntityPart for Body {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(CANNON, Body);
}

pub fn state(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Cannon> {
    match STATE.get_existing(host, Holder::Entity(entity.id())) {
        Ok(state) => Some(state.unwrap_or_default()),
        Err(error) => {
            log::error!("a cannon's state cannot be read: {error:?}");
            None
        }
    }
}

pub fn set_state(host: &mut dyn ServerHost, entity: EntityRef, state: Cannon) -> bool {
    STATE.set(host, Holder::Entity(entity.id()), state).is_ok()
}

pub fn place_cannon(
    host: &mut dyn ServerHost,
    level: LevelRef,
    foot: V3,
    yaw: f32,
) -> Option<EntityRef> {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, RAISED]);
    level.spawn_entity(host, CANNON, foot, &spawn)
}

pub fn face(host: &mut dyn ServerHost, cannon: EntityRef, rider_yaw: f32, pitch: f32) {
    let yaw = (rider_yaw + 180.0).rem_euclid(360.0);
    cannon.set_rotation(host, yaw, pitch);
}

pub fn rng(host: &mut dyn ServerHost, level: LevelRef) -> XorShift64 {
    let seed = level.with_random(host, |random| random.next_double().to_bits());
    XorShift64::new(seed.unwrap_or_default())
}

pub fn struck(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    amount: u32,
    shooter: Option<EntityRef>,
) -> bool {
    let riders_shot = shooter.is_some() && shooter == seat::rider(host, entity);
    hit(host, entity, amount, false, riders_shot);
    true
}

pub fn hit(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    amount: u32,
    fire: bool,
    riders_shot: bool,
) -> bool {
    if riders_shot || entity.is_alive(host) != Some(true) {
        return false;
    }
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return false;
    };
    let Some(mut cannon) = state(host, entity) else {
        return false;
    };
    let mut rng = rng(host, level);
    let Some(mut drops) = cannon.hit(amount, fire, riders_shot, &mut rng) else {
        let rocks = Some((cannon.rock_side, cannon.damage_sum));
        show(host, level, entity, cannon.powered, rocks);
        set_state(host, entity, cannon);
        return false;
    };
    if cannon.load != Load::Empty {
        drops.retain(|drop| !matches!(drop, Drop::CannonBall | Drop::Gunpowder));
        drops.extend([Drop::CannonBall, Drop::Gunpowder]);
    }
    seat::throw_off(host, entity);
    entity.discard(host);
    for drop in drops {
        drop_item(host, level, at, drop_id(drop));
    }
    true
}

pub fn drop_item(host: &mut dyn ServerHost, level: LevelRef, [x, y, z]: V3, id: &str) {
    let stack = item(host, id).and_then(|key| ItemStack::new(key, 1));
    let Some(stack) = stack else {
        log::error!("no {id} is dropped: there is no such item");
        return;
    };
    if let Err(error) = level.spawn_item(host, x, y, z, stack, 10) {
        log::error!("no {id} is dropped: {error:?}");
    }
}

fn drop_id(drop: Drop) -> &'static str {
    match drop {
        Drop::Cannon => CANNON,
        Drop::IronIngot => "minecraft:iron_ingot",
        Drop::Flint => "minecraft:flint",
        Drop::Log => "minecraft:oak_log",
        Drop::CannonBall => CANNON_BALL,
        Drop::Gunpowder => GUNPOWDER,
    }
}

fn item(host: &dyn ServerHost, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}

pub fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    powered: bool,
    rocks: Option<(i32, u32)>,
) {
    let holder = Holder::Entity(entity.id());
    let before = SHOWN.get_existing(host, holder).ok().flatten();
    let turned = entity.rotation(host).unwrap_or_default();
    let was = before.map_or(turned, |before| [before.yaw, before.pitch]);
    let mut look = Look {
        powered,
        yaw: was[0],
        pitch: was[1],
        ..before.unwrap_or_default()
    };
    if rocks.is_none() || before.is_none() {
        look.was = was;
        [look.yaw, look.pitch] = follow(was, turned);
    }
    if let Some((rock_side, damage)) = rocks {
        look.hit_at = level.game_time(host).unwrap_or(0);
        look.rock_side = rock_side;
        look.damage = damage;
    }
    if before != Some(look)
        && let Err(error) = SHOWN.set(host, holder, look)
    {
        log::error!("the look of a cannon or dummy is not sent: {error:?}");
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(level), Some(foot)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    if in_void(host, level, foot) {
        seat::throw_off(host, entity);
        entity.discard(host);
        return;
    }
    let rider = seat::rider(host, entity);
    for hit in arrows_into(host, level, entity) {
        if hit.shooter.is_none() || hit.shooter != rider {
            hit.strikes_cannon(host, entity);
        }
        if entity.is_alive(host) != Some(true) {
            return;
        }
    }
    let Some(before) = state(host, entity) else {
        return;
    };
    let mut cannon = before.clone();
    let mut rng = rng(host, level);
    if let Some(sound) = cannon.tick(&mut rng) {
        let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
        let source = SoundSource::Neutral;
        level.play_sound(host, sound.event, foot, source, volume, pitch);
    }
    let vel = entity.velocity(host).unwrap_or_default();
    if projectile::wet(host, level, foot) {
        cannon.fall = Fall::default();
    }
    let vel = cannon.motion(vel, entity.on_ground(host) == Some(true));
    if Cannon::throws_rider(vel) {
        seat::throw_off(host, entity);
    }
    let rider = seat::rider(host, entity);
    if let Some([yaw, pitch]) = rider.and_then(|rider| rider.rotation(host)) {
        face(host, entity, yaw, pitch);
    }
    let landed = travel(host, entity, &mut cannon.fall, vel);
    show(host, level, entity, cannon.powered, None);
    if cannon != before {
        set_state(host, entity, cannon);
    }
    push_aside(host, level, entity, rider);
    if let Some(blocks) = landed
        && hit(host, entity, Cannon::fall_damage(blocks), false, false)
    {
        return;
    }
    let foot = entity.position(host).unwrap_or(foot);
    let burn = clear_snow(host, level, foot);
    if burn > 0 && hit(host, entity, burn, true, false) {
        return;
    }
    seat::follow(host, entity);
    if seat::jumps(host, entity) {
        shoot(host, level, entity);
    }
}

fn shoot(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef) -> Option<()> {
    let rider = seat::rider(host, entity)?;
    host.player(rider.known_uuid(host)?)?;
    let foot = entity.position(host)?;
    let [yaw, pitch] = rider.rotation(host)?;
    let mut cannon = state(host, entity)?;
    if !allowed(CANNON) {
        return None;
    }
    let mut rng = rng(host, level);
    let aim = (f64::from(yaw), f64::from(pitch));
    let ball = cannon.shoot(foot, aim, true, &mut rng)?;
    let muzzle = ball.pos;
    let ball = cannon_ball::launch(host, level, ball, Some(rider))?;
    if !set_state(host, entity, cannon) {
        projectile::remove(host, ball);
        return None;
    }
    let shot = Dispense {
        kind: Kind::CannonBall,
        also_uses: None,
    };
    for sound in shot.sounds(&mut rng) {
        let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
        let source = SoundSource::Neutral;
        level.play_sound(host, sound.event, muzzle, source, volume, pitch);
    }
    let [ahead, _, along] = look(f64::from(yaw), 0.0);
    for _ in 0..SMOKES {
        let at = [
            foot[0] + ahead * SMOKE_AHEAD - rng.unit() * 0.5,
            foot[1] + 0.5 + rng.unit() * 0.5,
            foot[2] + along * SMOKE_AHEAD - rng.unit() * 0.5,
        ];
        let drift = [(); 3].map(|()| rng.unit() * 0.1);
        projectile::puff(host, level, Puff::Smoke, at, drift);
    }
    let kick = if pitch > 0.0 { KICK } else { -KICK };
    let turn = format!("rotate @s {yaw} {}", (pitch + kick).clamp(-90.0, 90.0));
    if !rider.run_command_silent(host, &turn, PermissionLevel::Gamemasters) {
        log::error!("a cannon shot did not turn its rider's view");
    }
    hit(host, entity, SHOT_DAMAGE, false, false);
    Some(())
}

pub fn in_void(host: &dyn ServerHost, level: LevelRef, foot: V3) -> bool {
    let bottom = level.height(host).map_or(-64.0, |(low, _)| f64::from(low));
    foot[1] < bottom - VOID_DEPTH
}

pub fn travel(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    fall: &mut Fall,
    vel: V3,
) -> Option<u32> {
    let moved = entity.displace(host, vel, MoveCause::SelfMovement);
    let Some(moved) = moved else {
        entity.set_velocity(host, [0.0; 3]);
        return None;
    };
    let on_ground = entity.on_ground(host) == Some(true);
    let kept = std::array::from_fn(|i| {
        let stopped = (moved[i] - vel[i]).abs() > 1.0e-5;
        if stopped || vel[i].abs() < 1.0e-4 {
            0.0
        } else {
            vel[i]
        }
    });
    entity.set_velocity(host, kept);
    fall.moved(moved[1], on_ground)
}

fn can_be_pushed(host: &dyn ServerHost, entity: EntityRef) -> bool {
    host.living(entity).is_some()
        || entity.kind(host).is_some_and(|kind| {
            let kind = kind.id(host);
            ["boat", "raft", "minecart"]
                .iter()
                .any(|vehicle| kind.ends_with(vehicle))
        })
}

pub fn push_aside(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    rider: Option<EntityRef>,
) {
    let (Some(at), Some([low, high])) = (entity.position(host), entity.bounding_box(host)) else {
        return;
    };
    let low = [low[0] - 0.2, low[1], low[2] - 0.2];
    let high = [high[0] + 0.2, high[1], high[2] + 0.2];
    for other in level.entities_in(host, low, high).unwrap_or_default() {
        if other == entity || Some(other) == rider || !can_be_pushed(host, other) {
            continue;
        }
        let Some(there) = other.position(host) else {
            continue;
        };
        let (x, z) = (there[0] - at[0], there[2] - at[2]);
        let far = x.abs().max(z.abs());
        if far >= 0.01 {
            let root = far.sqrt();
            let force = 0.05 * (1.0 / root).min(1.0) / root;
            other.push(host, [x * force, 0.0, z * force]);
        }
    }
}

pub fn clear_snow(host: &mut dyn ServerHost, level: LevelRef, foot: V3) -> u32 {
    let mut game = Game::at(host, level);
    let mut burn = 0;
    for cell in snow_cells(foot) {
        match game.native_block(cell).as_str() {
            "minecraft:snow" => {
                game.set_block(cell, "minecraft:air");
            }
            "minecraft:fire" | "minecraft:soul_fire" => burn = burn.max(1),
            "minecraft:lava" => burn = burn.max(4),
            _ => {}
        }
    }
    burn
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != CANNON || event.hand != Hand::Main {
        return None;
    }
    if let HostSide::Server(host) = host {
        let cannon = event.entity_ref(host)?;
        let player = host.acting_player()?;
        let holds_ball = event
            .stack
            .is_some_and(|stack| stack.item().id(host) == CANNON_BALL);
        if !(holds_ball && allowed(CANNON) && load(host, cannon, player)) {
            get_on_or_off(host, cannon, player);
        }
    }
    Some(InteractionResult::Success)
}

fn get_on_or_off(host: &mut dyn ServerHost, cannon: EntityRef, player: PlayerRef) {
    match seat::rider(host, cannon) {
        Some(rider) if rider == player.entity() => seat::throw_off(host, cannon),
        Some(_) => {}
        None => {
            seat::sit(host, cannon, player);
        }
    }
}

fn load(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef) -> bool {
    let Some(mut cannon) = state(host, entity) else {
        return false;
    };
    if !cannon.start_loading() {
        return false;
    }
    host.transaction(|host, _| {
        let taken = take_one(host, player, CANNON_BALL)
            && take_one(host, player, GUNPOWDER)
            && set_state(host, entity, cannon);
        if taken { Ok(()) } else { Err(()) }
    })
    .is_ok()
}

pub fn take_one(host: &mut dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let found = slots
        .into_iter()
        .find(|(_, stack)| stack.item().id(host) == id);
    found.is_some_and(|(slot, stack)| {
        player
            .set_inventory_slot(host, slot, stack.shrink(1))
            .is_ok()
    })
}

fn strike(
    host: &mut dyn ServerHost,
    target: EntityRef,
    amount: u32,
    attacker: Option<EntityRef>,
) -> bool {
    let kind = target.kind(host).map(|kind| kind.id(host).to_string());
    match kind.as_deref().and_then(own_name) {
        Some("cannon") => hit(host, target, amount, false, false),
        Some("training_dummy") => dummy::struck(host, target, amount, attacker),
        _ => false,
    }
}

pub fn attack_entity(host: &mut dyn ServerHost, event: &AttackEntityEvent<'_>) {
    if !matches!(own_name(event.kind), Some("cannon" | "training_dummy")) {
        return;
    }
    let (Some(target), Some(player)) = (event.entity_ref(host), host.acting_player()) else {
        return;
    };
    let full = host
        .living(player.entity())
        .and_then(|living| living.attribute_value(host, "minecraft:attack_damage"))
        .unwrap_or(1.0);
    let charge = f64::from(player.attack_strength_scale(host, 0.5).unwrap_or(1.0));
    let amount = (full * (0.2 + charge * charge * 0.8)).round().max(0.0) as u32;
    strike(host, target, amount, Some(player.entity()));
}

pub struct ArrowHit {
    arrow: EntityRef,
    at: V3,
    amount: u32,
    shooter: Option<EntityRef>,
}

impl ArrowHit {
    pub fn strikes_dummy(&self, host: &mut dyn ServerHost, target: EntityRef) {
        dummy::struck(host, target, self.amount, Some(self.arrow));
        self.bounce(host);
    }

    fn strikes_cannon(&self, host: &mut dyn ServerHost, target: EntityRef) {
        struck(host, target, self.amount, self.shooter);
        if is_trident(host, self.arrow) {
            self.bounce(host);
        } else {
            self.arrow.discard(host);
        }
    }

    fn bounce(&self, host: &mut dyn ServerHost) {
        let vel = self.arrow.velocity(host).unwrap_or_default();
        self.arrow.add_tag(host, SPENT);
        self.arrow.teleport_to(host, self.at, None);
        self.arrow.set_velocity(host, vel.map(|axis| axis * -0.1));
    }
}

fn is_trident(host: &dyn ServerHost, arrow: EntityRef) -> bool {
    arrow
        .kind(host)
        .is_some_and(|kind| kind.id(host) == "minecraft:trident")
}

pub fn arrows_into(host: &mut dyn ServerHost, level: LevelRef, target: EntityRef) -> Vec<ArrowHit> {
    let Some([low, high]) = target.bounding_box(host) else {
        return Vec::new();
    };
    let grown = [low.map(|c| c - TARGET_GROW), high.map(|c| c + TARGET_GROW)];
    let low = grown[0].map(|c| c - ARROW_REACH);
    let high = grown[1].map(|c| c + ARROW_REACH);
    let near = level.entities_in(host, low, high).unwrap_or_default();
    near.into_iter()
        .filter_map(|arrow| arrow_into(host, level, arrow, grown))
        .collect()
}

fn arrow_into(
    host: &mut dyn ServerHost,
    level: LevelRef,
    arrow: EntityRef,
    target: [V3; 2],
) -> Option<ArrowHit> {
    let flying = host.projectile(arrow)?;
    let trident = is_trident(host, arrow);
    let base = flying.base_damage(host);
    if !trident && base.is_none() {
        return None;
    }
    let (from, to) = (arrow.previous_position(host)?, arrow.position(host)?);
    if from == to {
        return None;
    }
    let way: V3 = std::array::from_fn(|i| to[i] - from[i]);
    let part = projectile::met(from, to, target)?;
    if arrow.tags(host)?.iter().any(|tag| tag == SPENT) {
        return None;
    }
    let amount = match base {
        Some(base) if !trident => {
            let speed = length(way).max(length(arrow.velocity(host)?));
            let amount = (speed * base).ceil().max(0.0) as u32;
            if flying.critical(host) == Some(true) {
                let more = rng(host, level).next_u64() % u64::from(amount / 2 + 2);
                amount.saturating_add(more as u32)
            } else {
                amount
            }
        }
        _ => TRIDENT_DAMAGE,
    };
    Some(ArrowHit {
        arrow,
        at: std::array::from_fn(|i| from[i] + way[i] * part),
        amount,
        shooter: flying.owner(host),
    })
}

pub fn lightning_strike(host: &mut dyn ServerHost, event: &LightningStrikeEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    let low = [x - 2.5, y - 3.0, z - 2.5];
    let high = [x + 3.5, y + 9.0, z + 3.5];
    for target in level.entities_in(host, low, high).unwrap_or_default() {
        if !dummy::lightning(host, target) {
            strike(host, target, LIGHTNING_DAMAGE, None);
        }
    }
}

static BLAST_RADIUS: AtomicU32 = AtomicU32::new(0);

pub fn explosion_prime(event: &ExplosionPrimeEvent) {
    BLAST_RADIUS.store(event.radius.to_bits(), Ordering::Relaxed);
}

pub fn explosion_detonate(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
    cannon_ball::spare_shooter(event);
    let reach = f64::from(f32::from_bits(BLAST_RADIUS.load(Ordering::Relaxed))) * 2.0;
    if reach <= 0.0 {
        return;
    }
    let center = event.center;
    event.entities.retain(|&target| {
        let kind = target.kind(host).map(|kind| kind.id(host).to_string());
        if !matches!(
            kind.as_deref().and_then(own_name),
            Some("cannon" | "training_dummy")
        ) {
            return true;
        }
        match blast_damage(host, target, center, reach) {
            Some(amount) => !strike(host, target, amount, None),
            None => true,
        }
    });
}

fn blast_damage(host: &dyn ServerHost, target: EntityRef, center: V3, reach: f64) -> Option<u32> {
    let at = target.position(host)?;
    let away: f64 = (0..3).map(|i| (at[i] - center[i]).powi(2)).sum();
    let away = away.sqrt() / reach;
    if away > 1.0 {
        return None;
    }
    let level = target.level(host)?;
    let [low, high] = target.bounding_box(host)?;
    let mut seen = 0;
    for point in 0..27 {
        let part = [point % 3, point / 3 % 3, point / 9].map(|p| 0.1 + 0.4 * f64::from(p));
        let from = std::array::from_fn(|i| low[i] + (high[i] - low[i]) * part[i]);
        let clip = level.clip(host, from, center, ClipBlock::Collider, ClipFluid::None);
        seen += i32::from(clip.is_none_or(|hit| hit.miss));
    }
    let force = (1.0 - away) * f64::from(seen) / 27.0;
    Some(((force * force + force) / 2.0 * 8.0 * reach + 1.0) as u32)
}
