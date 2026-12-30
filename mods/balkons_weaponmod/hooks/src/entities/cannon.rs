use super::{dummy, seat};
use balkons_weaponmod::cannon::{Cannon, Drop, Fall, LIGHTNING_DAMAGE, Load, snow_cells};
use balkons_weaponmod::{MOD_ID, V3, own_name};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::game::Game;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

pub const CANNON: &str = "balkons_weaponmod:cannon";
pub const CANNON_BALL: &str = "balkons_weaponmod:cannon_ball";
pub const GUNPOWDER: &str = "minecraft:gunpowder";
pub const LOOK: &str = "balkons_weaponmod:cannon_look";

const EMPTY: i32 = -1;
const LOADED: i32 = -2;
const VOID_DEPTH: f64 = 64.0;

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
        let &[powered, yaw, pitch, hit_at, rock_side, damage] = all.as_slice() else {
            return None;
        };
        Some(Self {
            powered: powered != 0,
            yaw: f32::from_bits(yaw as u32),
            pitch: f32::from_bits(pitch as u32),
            hit_at,
            rock_side: rock_side as i32,
            damage: damage as u32,
        })
    }

    pub fn of(values: &EntityRenderStateValues) -> Self {
        match values.get(LOOK) {
            Some(Tag::Compound(saved)) => Self::decode(saved).unwrap_or_default(),
            _ => Self::default(),
        }
    }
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

struct Seen;

impl EntityRenderStateModifier for Seen {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let Ok(all) = host.query(&SHOWN) else {
            return Ok(());
        };
        let own = all
            .iter()
            .flatten()
            .find(|row| matches!(row.holder, AttachmentHolder::Entity(other) if other == entity));
        if let Some(row) = own {
            values.set(LOOK, Tag::Compound(row.value.encode()));
        }
        Ok(())
    }
}

pub fn register_render_state(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    for kind in [CANNON, dummy::DUMMY] {
        event.modifiers.register(kind.to_string(), Arc::new(Seen));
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

pub fn register_renderers(_: &mut RegisterEntityRenderersEvent<'_>) {}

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
    spawn.rotation = Some([yaw, 0.0]);
    level.spawn_entity(host, CANNON, foot, &spawn)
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
    let Some(drops) = cannon.hit(amount, fire, riders_shot, &mut rng) else {
        let rocks = Some((cannon.rock_side, cannon.damage_sum));
        show(host, level, entity, cannon.powered, rocks);
        set_state(host, entity, cannon);
        return false;
    };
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
    let [yaw, pitch] = entity.rotation(host).unwrap_or_default();
    let mut look = Look {
        powered,
        yaw,
        pitch,
        ..before.unwrap_or_default()
    };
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
    let vel = cannon.motion(vel, entity.on_ground(host) == Some(true));
    if Cannon::throws_rider(vel) {
        seat::throw_off(host, entity);
    }
    let rider = seat::rider(host, entity);
    if let Some([yaw, pitch]) = rider.and_then(|rider| rider.rotation(host)) {
        entity.set_rotation(host, yaw, pitch);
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
    if burn > 0 {
        hit(host, entity, burn, true, false);
    }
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
        if other == entity || Some(other) == rider || host.living(other).is_none() {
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
        if !(holds_ball && load(host, cannon, player)) {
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
        strike(host, target, LIGHTNING_DAMAGE, None);
    }
}

static BLAST_RADIUS: AtomicU32 = AtomicU32::new(0);

pub fn explosion_prime(event: &ExplosionPrimeEvent) {
    BLAST_RADIUS.store(event.radius.to_bits(), Ordering::Relaxed);
}

pub fn explosion_detonate(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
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
