use super::planes::{Planes, WHITE};
use super::projectile::{self, Air, Flight, Projectile};
use crate::items::allowed;
use ferris_weaponry::flight::Kind;
use ferris_weaponry::hits::{After, flail_damage};
use ferris_weaponry::tether::Owner;
use ferris_weaponry::{MOD_ID, V3, look, own_name};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const OUT_PROPERTY: &str = "ferris_weaponry:flail_out";
const BLACK: u32 = 0xFF00_0000;
const CHAIN_PIECES: usize = 16;
const MOST_CHAINS: usize = 128;
const OWNER_NEAR: f64 = 8.0;

const MATERIALS: [(&str, u32, u32); 5] = [
    ("wooden_flail", 0, 0x99_6619),
    ("stone_flail", 1, 0x80_8080),
    ("iron_flail", 2, WHITE),
    ("diamond_flail", 3, 0x00_CCCC),
    ("golden_flail", 0, 0xFF_E600),
];

fn material(id: &str) -> Option<(&'static str, u32, u32)> {
    let name = own_name(id)?;
    MATERIALS.into_iter().find(|(path, ..)| *path == name)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    pub owner: u128,
    pub item: String,
}

pub static HELD: AttachmentType<Held> = AttachmentType {
    namespace: MOD_ID,
    name: "flail_owner",
    default: Held::default,
    codec: Some(AttachmentCodec {
        encode: |held| {
            let mut saved = Compound::new();
            let owner = vec![(held.owner >> 64) as i64, held.owner as i64];
            saved.insert("owner".into(), Tag::LongArray(owner));
            saved.insert("item".into(), Tag::String(held.item.as_str().into()));
            Ok(saved)
        },
        decode: |saved| {
            let (Some(Tag::LongArray(owner)), Some(Tag::String(item))) =
                (saved.get(&"owner".into()), saved.get(&"item".into()))
            else {
                return Err(AttachmentError::Decode);
            };
            let [high, low] = owner[..] else {
                return Err(AttachmentError::Decode);
            };
            Ok(Held {
                owner: u128::from(high as u64) << 64 | u128::from(low as u64),
                item: item.to_string().map_err(|_| AttachmentError::Decode)?,
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

fn owner(air: &Air<'_>, flight: &Flight) -> Option<Owner> {
    let host = &*air.host;
    let entity = air.shooter?;
    let flail = flight.stack(host)?.item();
    let living = host.living(entity)?;
    let [yaw, pitch] = entity.rotation(host)?.map(f64::from);
    let holds_flail = [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .filter_map(|slot| living.equipment(host, slot))
        .any(|stack| stack.item() == flail)
        && allowed(&flail.id(host));
    Some(Owner {
        feet: entity.position(host)?,
        yaw,
        pitch,
        holds_flail,
    })
}

struct Ball;

impl Projectile for Ball {
    fn carried_damage(&self, host: &dyn ServerHost, flight: &Flight) -> u32 {
        let level = flight
            .stack(host)
            .and_then(|stack| material(&stack.item().id(host)))
            .map_or(0, |(_, level, _)| level);
        flail_damage(level)
    }

    fn on_entity_hit(
        &self,
        air: &mut Air<'_>,
        flight: &mut Flight,
        _: EntityRef,
        _: bool,
        after: After,
    ) {
        if after == After::PulledBack
            && let Some(owner) = owner(air, flight)
        {
            flight.tether.pull(&mut flight.shot, &owner);
        }
    }

    fn end_tick(&self, air: &mut Air<'_>, flight: &mut Flight) -> bool {
        let owner = owner(air, flight);
        flight.tether.end_tick(&mut flight.shot, owner.as_ref())
    }
}

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::Flail, Ball);
}

static DRAWN: Mutex<Option<HashMap<u32, V3>>> = Mutex::new(None);

struct Drawn;

impl EntityRenderer for Drawn {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let tint = match super::seen::values(entity).get(projectile::ITEM) {
            Some(Tag::String(item)) => item.to_string().ok().and_then(|id| material(&id)),
            _ => None,
        };
        Planes::flail().draw(entity, draw, tint.map_or(WHITE, |(_, _, tint)| tint));
        if let Some(pose) = draw.entity_transform() {
            let mut drawn = lock(&DRAWN);
            let drawn = drawn.get_or_insert_default();
            if drawn.len() < MOST_CHAINS {
                drawn.insert(entity.id, pose.position_at(entity.partial));
            }
        }
        Ok(())
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let id = projectile::entity_id(Kind::Flail);
    event.renderers.register(id, Arc::new(Drawn));
}

fn find_owner(host: &dyn ClientHost, uuid: u128, ball: V3) -> Option<EntityRef> {
    if let Some(local) = host.local_player().filter(|local| local.uuid() == uuid) {
        return Some(local.entity());
    }
    let level = host.client_session().client_level()?;
    let low = ball.map(|c| c - OWNER_NEAR);
    let high = ball.map(|c| c + OWNER_NEAR);
    let near = level.entities_in(host, low, high)?;
    near.into_iter()
        .find(|entity| entity.known_uuid(host) == Some(uuid))
}

fn is_local(host: &dyn ClientHost, uuid: u128) -> bool {
    host.local_player()
        .is_some_and(|local| local.uuid() == uuid)
}

fn hand(host: &dyn ClientHost, view: &WorldRenderView, uuid: u128, ball: V3) -> Option<V3> {
    let owner = find_owner(host, uuid, ball)?;
    let local = is_local(host, uuid);
    let partial = view.partial_tick;
    let along = |from: V3, way: V3, far: f64| std::array::from_fn(|i| from[i] + way[i] * far);
    if local && host.camera_type().is_first_person() {
        let [yaw, pitch] = match host.camera() {
            Some(camera) => [camera.yaw, camera.pitch],
            None => owner.rotation(host)?,
        }
        .map(f64::from);
        let hand = along(view.camera, look(yaw + 90.0, 0.0), 0.5);
        let hand = along(hand, look(yaw, pitch - 90.0), 0.03);
        return Some(along(hand, look(yaw, pitch), 0.8));
    }
    let feet = owner.position_at(host, partial)?;
    let body = host.local_body_yaw().filter(|_| local);
    let yaw = match body {
        Some([now, before]) => {
            let turn = (now - before + 180.0).rem_euclid(360.0) - 180.0;
            f64::from(before + turn * partial)
        }
        None => owner.rotation(host).map_or_else(
            || (feet[0] - ball[0]).atan2(ball[2] - feet[2]).to_degrees() - 27.0,
            |[yaw, _]| f64::from(yaw),
        ),
    };
    let eye = [
        feet[0],
        feet[1] + owner.eye_height(host).unwrap_or(1.62) - 0.45,
        feet[2],
    ];
    let hand = along(eye, look(yaw + 90.0, 0.0), 0.35);
    Some(along(hand, look(yaw, 0.0), 0.85))
}

pub fn draw_chains(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let drawn = lock(&DRAWN).take().unwrap_or_default();
    if drawn.is_empty() {
        return;
    }
    let Ok(all) = host.query(&HELD) else {
        return;
    };
    let mut lines = Vec::new();
    for row in all.iter().flatten() {
        let AttachmentHolder::Entity(ball) = row.holder else {
            continue;
        };
        let Some(&[x, y, z]) = drawn.get(&ball.id()) else {
            continue;
        };
        let from = [x, y + 0.25, z];
        let Some(to) = hand(host, event.view, row.value.owner, [x, y, z]) else {
            continue;
        };
        let at = |piece: usize| -> V3 {
            let t = piece as f64 / CHAIN_PIECES as f64;
            let part = [t, (t * t + t) / 2.0, t];
            std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part[i])
        };
        lines.extend(
            (0..CHAIN_PIECES)
                .map(|i| WorldLine::new(at(i), at(i + 1), BLACK, 2.0, WorldDepth::Tested)),
        );
    }
    if let Err(error) = event.draw.lines(&lines) {
        log::debug!("flail chains not drawn: {error:?}");
    }
}

fn held_by(host: &dyn ClientHost, uuid: u128, ball: V3) -> Vec<ItemStack> {
    if is_local(host, uuid) {
        return [Hand::Main, Hand::Off]
            .into_iter()
            .filter_map(|hand| host.local_held_stack(hand))
            .collect();
    }
    let equipment = find_owner(host, uuid, ball)
        .and_then(|owner| host.client_living_snapshot(owner))
        .and_then(|snapshot| snapshot.equipment);
    equipment
        .into_iter()
        .flat_map(|slots| slots.into_iter().take(2).flatten())
        .collect()
}

pub fn item_model_property(host: &dyn ClientHost, event: &mut ItemModelPropertyEvent<'_>) {
    if event.property != OUT_PROPERTY {
        return;
    }
    let Ok(all) = host.query(&HELD) else {
        return;
    };
    let stack = &event.stack;
    let id = stack.item().id(host).to_string();
    event.value = all.iter().flatten().any(|row| {
        let AttachmentHolder::Entity(ball) = row.holder else {
            return false;
        };
        row.value.item == id
            && ball.position(host).is_some_and(|at| {
                held_by(host, row.value.owner, at)
                    .iter()
                    .any(|held| held.item() == stack.item() && held.damage() == stack.damage())
            })
    });
}
