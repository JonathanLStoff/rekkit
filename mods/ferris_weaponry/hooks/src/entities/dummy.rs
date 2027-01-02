use super::cannon::{arrows_into, clear_snow, drop_item, in_void, push_aside, rng, show, travel};
use super::projectile::wet;
use ferris_weaponry::cannon::Fall;
use ferris_weaponry::dummy::{BURN_TICKS, Cause, DURABILITY, Dummy, LIGHTNING_DAMAGE};
use ferris_weaponry::{MOD_ID, V3, own_name};
use mod_api::*;

pub const DUMMY: &str = "ferris_weaponry:training_dummy";

const LEATHER: &str = "minecraft:leather";
const WEAPONS: [&str; 7] = [
    "blowgun",
    "blunderbuss",
    "crossbow",
    "fire_rod",
    "javelin",
    "musket",
    "musket_bayonet",
];
const WEAPONS_BY_MATERIAL: [&str; 6] = [
    "_battleaxe",
    "_flail",
    "_halberd",
    "_knife",
    "_spear",
    "_warhammer",
];

static STATE: AttachmentType<Dummy> = AttachmentType {
    namespace: MOD_ID,
    name: "training_dummy",
    default: Dummy::default,
    codec: Some(AttachmentCodec {
        encode: |dummy| {
            let mut saved = Compound::new();
            saved.insert("durability".into(), Tag::Int(dummy.durability as i32));
            Ok(saved)
        },
        decode: |saved| {
            let durability = match saved.get(&"durability".into()) {
                Some(Tag::Int(left)) if *left > 0 => (*left as u32).min(DURABILITY),
                _ => DURABILITY,
            };
            Ok(Dummy {
                durability,
                ..Dummy::default()
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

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
    r.entity_part(DUMMY, Body);
}

pub fn state(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Dummy> {
    match STATE.get_existing(host, Holder::Entity(entity.id())) {
        Ok(state) => Some(state.unwrap_or_default()),
        Err(error) => {
            log::error!("a training dummy's state cannot be read: {error:?}");
            None
        }
    }
}

fn set_state(host: &mut dyn ServerHost, entity: EntityRef, state: Dummy) {
    if let Err(error) = STATE.set(host, Holder::Entity(entity.id()), state) {
        log::error!("a training dummy's state is not kept: {error:?}");
    }
}

pub fn place_dummy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    foot: V3,
    yaw: f32,
) -> Option<EntityRef> {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    level.spawn_entity(host, DUMMY, foot, &spawn)
}

pub fn struck(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    amount: u32,
    attacker: Option<EntityRef>,
) -> bool {
    let cause = match attacker {
        Some(_) => Cause::Someone,
        None => Cause::Nobody,
    };
    hit(host, entity, amount, cause)
}

pub fn lightning(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    if entity.kind(host).is_none_or(|kind| kind.id(host) != DUMMY) {
        return false;
    }
    if let Some(mut dummy) = state(host, entity) {
        dummy.burning = BURN_TICKS;
        set_state(host, entity, dummy);
        hit(host, entity, LIGHTNING_DAMAGE, Cause::Nobody);
    }
    true
}

pub fn shot(host: &mut dyn ServerHost, entity: EntityRef, amount: u32, vel: &mut V3) -> bool {
    hit(host, entity, amount, Cause::Shot(vel));
    false
}

fn hit(host: &mut dyn ServerHost, entity: EntityRef, amount: u32, cause: Cause<'_>) -> bool {
    if amount == 0 || entity.is_alive(host) != Some(true) {
        return false;
    }
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return false;
    };
    let Some(mut dummy) = state(host, entity) else {
        return false;
    };
    let hit = dummy.hit(amount, cause, &mut rng(host, level));
    if let Some(sound) = hit.sound {
        let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
        level.play_sound(host, sound.event, at, SoundSource::Neutral, volume, pitch);
    }
    let Some(leather) = hit.leather else {
        let rocks = Some((dummy.rock_side, dummy.rock_sum));
        show(host, level, entity, false, rocks);
        set_state(host, entity, dummy);
        return false;
    };
    entity.discard(host);
    for _ in 0..leather {
        drop_item(host, level, at, LEATHER);
    }
    true
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(level), Some(foot)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    if in_void(host, level, foot) {
        entity.discard(host);
        return;
    }
    for hit in arrows_into(host, level, entity) {
        hit.strikes_dummy(host, entity);
    }
    let Some(before) = state(host, entity) else {
        return;
    };
    let mut dummy = before.clone();
    dummy.tick();
    let in_water = wet(host, level, foot);
    if in_water {
        dummy.fall = Fall::default();
    }
    let vel = entity.velocity(host).unwrap_or_default();
    let vel = dummy.motion(vel, entity.on_ground(host) == Some(true));
    let landed = travel(host, entity, &mut dummy.fall, vel);
    show(host, level, entity, false, None);
    let foot = entity.position(host).unwrap_or(foot);
    let contact = clear_snow(host, level, foot);
    let burn = dummy.burn(contact, in_water);
    if dummy != before {
        set_state(host, entity, dummy);
    }
    push_aside(host, level, entity, None);
    if let Some(blocks) = landed
        && hit(host, entity, blocks, Cause::Nobody)
    {
        return;
    }
    hit(host, entity, burn, Cause::Nobody);
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != DUMMY || event.hand != Hand::Main {
        return None;
    }
    let stack = event.stack.as_ref();
    match host {
        HostSide::Server(host) => {
            if stack.is_some_and(|stack| is_weapon(&stack.item().id(host), host.tags(), stack)) {
                return None;
            }
            let entity = event.entity_ref(host)?;
            if entity.is_alive(host) != Some(true) {
                return None;
            }
            let (level, at) = (entity.level(host)?, entity.position(host)?);
            entity.discard(host);
            drop_item(host, level, at, DUMMY);
        }
        HostSide::Client(host) => {
            if stack.is_some_and(|stack| is_weapon(&stack.item().id(host), host.tags(), stack)) {
                return None;
            }
        }
    }
    Some(InteractionResult::Success)
}

fn is_weapon(id: &str, tags: &dyn Tags, stack: &ItemStack) -> bool {
    if let Some(name) = own_name(id) {
        return WEAPONS.contains(&name)
            || WEAPONS_BY_MATERIAL.iter().any(|end| name.ends_with(end));
    }
    ["minecraft:swords", "minecraft:enchantable/bow"]
        .into_iter()
        .filter_map(|tag| tags.key(&Identifier::parse(tag).ok()?))
        .any(|tag| tags.is_in_tag(stack.item(), tag) == Some(true))
}
