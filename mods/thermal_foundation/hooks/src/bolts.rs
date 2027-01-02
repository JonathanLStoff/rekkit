use crate::mobs::NAMESPACE;
use mod_api::*;
use tf::mobs::{BoltSpec, MOBS};

const LIFETIME: u32 = 200;
const GRACE_TICKS: u32 = 3;
const HIT_REACH: f64 = 0.5;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Shot {
    pub kind: usize,
    pub age: u32,
}

static SHOT: AttachmentType<Shot> = AttachmentType {
    namespace: "thermal_foundation",
    name: "mob_bolt",
    default: Shot::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub fn register(r: &mut dyn Registrar) {
    for spec in MOBS.iter() {
        let id = format!("{NAMESPACE}{}", spec.bolt.id);
        if let Err(error) = r.declare_general_entity(
            &id,
            GeneralEntityCategory::Misc,
            0.25,
            0.25,
            GeneralSavePolicy::NoSave,
            true,
            64,
            1,
            1,
            &[],
        ) {
            log::error!("thermal_foundation: bolt {id} not declared: {error:?}");
            continue;
        }
        r.entity_part(&id, Part);
    }
}

pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [f64; 3],
    aim: [f64; 3],
    kind: usize,
) {
    let spec = &MOBS[kind];
    let delta = [0, 1, 2].map(|axis| aim[axis] - origin[axis]);
    let length = delta.iter().map(|d| d * d).sum::<f64>().sqrt().max(1.0e-6);
    let vel = delta.map(|d| d / length * f64::from(spec.bolt.launch_speed));
    let mut body = EntitySpawn::new(SpawnBody::General);
    body.velocity = vel;
    let id = format!("{NAMESPACE}{}", spec.bolt.id);
    let Some(entity) = level.spawn_entity(host, &id, origin, &body) else {
        log::error!("thermal_foundation: bolt {id} could not be spawned");
        return;
    };
    if SHOT
        .set(host, Holder::Entity(entity.id()), Shot { kind, age: 0 })
        .is_err()
    {
        entity.discard(host);
        return;
    }
    level.play_sound(
        host,
        &format!("{NAMESPACE}{}", spec.attack_sound),
        origin,
        SoundSource::Hostile,
        2.0,
        1.0,
    );
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(shot) = SHOT
        .get_existing(host, Holder::Entity(entity.id()))
        .ok()
        .flatten()
    else {
        entity.discard(host);
        return;
    };
    let Some(spec) = MOBS.get(shot.kind).map(|mob| mob.bolt) else {
        entity.discard(host);
        return;
    };
    if shot.age >= LIFETIME {
        entity.discard(host);
        return;
    }
    let (Some(level), Some(pos), Some(vel)) = (
        entity.level(host),
        entity.position(host),
        entity.velocity(host),
    ) else {
        return;
    };
    let end = [0, 1, 2].map(|axis| pos[axis] + vel[axis]);
    let hit = level
        .clip(&*host, pos, end, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss);
    let at = hit.as_ref().map_or(end, |hit| hit.location);
    let target = if shot.age >= GRACE_TICKS {
        victim(&*host, level, entity, at)
    } else {
        None
    };
    if let Some(target) = target {
        strike(host, target, &spec);
        entity.discard(host);
        return;
    }
    if hit.is_some() {
        entity.discard(host);
        return;
    }
    let _ = entity.teleport_to(host, at, None);
    let _ = entity.set_velocity(host, [vel[0], vel[1] - f64::from(spec.gravity), vel[2]]);
    let _ = SHOT.set(
        host,
        Holder::Entity(entity.id()),
        Shot {
            age: shot.age + 1,
            ..shot
        },
    );
}

fn victim(
    host: &dyn ServerHost,
    level: LevelRef,
    me: EntityRef,
    at: [f64; 3],
) -> Option<EntityRef> {
    let low = at.map(|c| c - HIT_REACH);
    let high = at.map(|c| c + HIT_REACH);
    level
        .entities_in(host, low, high)?
        .into_iter()
        .find(|other| {
            other.id() != me.id()
                && host.living(*other).is_some()
                && other.is_alive(host) == Some(true)
        })
}

fn strike(host: &mut dyn ServerHost, target: EntityRef, spec: &BoltSpec) {
    let name = target
        .kind(&*host)
        .map(|kind| {
            let id = kind.id(&*host).to_string();
            id.strip_prefix(NAMESPACE).unwrap_or(&id).to_string()
        })
        .unwrap_or_default();
    let wet = target.is_in_water(&*host) == Some(true);
    let dealt = spec.damage(&name, wet);
    if !BoltSpec::status_applies(dealt, host.living(target).is_some()) {
        return;
    }
    let cause = format!("{NAMESPACE}{}", spec.damage_source);
    let _ = target.hurt(host, &cause, dealt, None, None);
    let Some(effect) = spec.effect else {
        return;
    };
    let Some(key) = host.effect_key(effect.id) else {
        return;
    };
    if let Some(living) = host.living(target) {
        living.add_effect(
            host,
            &ActiveEffect::new(
                key,
                effect.duration_ticks as i32,
                effect.amplifier as i32,
                false,
                true,
                true,
            ),
        );
    }
}

struct Part;

#[mod_api::horizon_part]
impl EntityPart for Part {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}
