//! The flying golden eye (`EntityGoldenEye`): it holds the eye it was thrown as, and at its end
//! that lies there. Saved with its chunk it has no time left, and ends right after it is loaded.

use mod_api::*;
use ox::eye::flight::{Life, SERVER, Step, throw};
use ox::eye::golden_eye_entity::{SIZE, STACK};

const PATH: &str = "golden_eye";
/// The entity has the name of the item.
pub const KIND: &str = "openblocks:golden_eye";
/// The original's 64 blocks, and a place told every eighth tick.
const TRACKING_CHUNKS: i32 = 4;
const UPDATE: i32 = 8;

const TURNED: [&str; 2] = ["Yaw", "Pitch"];

/// What an eye knows of itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    /// The eye it was thrown as, as the game saves an item. None when a command made it from
    /// nothing.
    stack: Option<Compound>,
    /// Its yaw and pitch. The engine tells a client only where an entity of a mod is.
    pub turned: [f32; 2],
}

/// On every flying eye. A client is told too: by this it finds them.
pub static KEPT: AttachmentType<Kept> = AttachmentType {
    namespace: "openblocks",
    name: "golden_eye",
    default: Kept::default,
    codec: Some(AttachmentCodec {
        encode: |kept| {
            let mut saved = Compound::new();
            if let Some(stack) = &kept.stack {
                saved.insert(STACK.into(), Tag::Compound(stack.clone()));
            }
            for (name, angle) in TURNED.into_iter().zip(kept.turned) {
                saved.insert(name.into(), Tag::Float(angle.to_bits()));
            }
            Ok(saved)
        },
        decode: |saved| {
            let stack = match saved.get(&STACK.into()) {
                Some(Tag::Compound(stack)) => Some(stack.clone()),
                _ => None,
            };
            let turned = TURNED.map(|name| match saved.get(&name.into()) {
                Some(Tag::Float(angle)) => Some(f32::from_bits(*angle)),
                _ => None,
            });
            let turned = turned.map(|angle| angle.filter(|a| a.is_finite()).unwrap_or_default());
            Ok(Kept { stack, turned })
        },
    }),
    copy_on_death: false,
    sync: true,
};

/// Never saved, as in the original.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Flight {
    life: Life,
    /// None for one that was loaded: it stays where it is.
    target: Option<[f64; 3]>,
}

static FLIGHT: AttachmentType<Flight> = AttachmentType {
    namespace: "openblocks",
    name: "golden_eye_flight",
    default: Flight::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

struct GoldenEye;

#[mod_api::horizon_part]
impl EntityPart for GoldenEye {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        SIZE,
        SIZE,
        GeneralSavePolicy::Save,
        true,
        TRACKING_CHUNKS,
        UPDATE,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    r.entity_part(KIND, GoldenEye);
}

/// Lets `stack` fly from the eyes of `owner` to `structure`. None, with nothing done, where it
/// cannot; only inside a transaction.
pub fn launch(
    host: &mut dyn ServerHost,
    owner: EntityRef,
    structure: [i32; 3],
    stack: &ItemStack,
) -> Option<EntityRef> {
    let level = owner.level(&*host)?;
    let [yaw, _] = owner.rotation(&*host)?;
    let way = throw(owner.position(&*host)?, yaw, structure);
    let kept = Kept {
        stack: Some(stack.to_saved_nbt(&*host)?),
        turned: way.turned,
    };
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some(way.turned);
    let eye = level.spawn_entity(host, KIND, way.from, &spawn)?;
    let flight = Flight {
        life: Life::THROWN,
        target: Some(way.to),
    };
    let holder = Holder::Entity(eye.id());
    if KEPT.set(host.attachments(), holder, kept).is_err()
        || FLIGHT.set(host.attachments(), holder, flight).is_err()
    {
        eye.discard(host);
        return None;
    }
    // Another mod may keep it out of the world.
    host.entity_is_valid(eye).then_some(eye)
}

fn tick(host: &mut dyn ServerHost, eye: EntityRef) -> Option<()> {
    let holder = Holder::Entity(eye.id());
    let mut flight = FLIGHT.get(host.attachments(), holder).unwrap_or_default();
    if !flight.life.tick() {
        return end(host, eye);
    }
    if let Err(error) = FLIGHT.set(host.attachments(), holder, flight) {
        log::error!("{KIND}: it does not know its time, so it ends: {error:?}");
        return end(host, eye);
    }
    let target = flight.target?;
    let from = eye.position(&*host)?;
    let way = match SERVER.step(from, target) {
        // Nothing takes it so far away that it would have to jump there.
        Step::Jump => std::array::from_fn(|i| target[i] - from[i]),
        Step::Move(way) => way,
    };
    if way != [0.0; 3] {
        eye.displace(host, way, MoveCause::SelfMovement);
    }
    Some(())
}

/// It goes, and what it was thrown as lies in its place. Both or neither: where nothing can be
/// dropped it stays, and tries again in its next tick.
fn end(host: &mut dyn ServerHost, eye: EntityRef) -> Option<()> {
    let level = eye.level(&*host)?;
    let [x, y, z] = eye.position(&*host)?;
    let kept = match KEPT.get(host.attachments(), Holder::Entity(eye.id())) {
        Ok(kept) => kept,
        Err(error) => {
            log::debug!("{KIND}: what it holds cannot be read, so it stays: {error:?}");
            return None;
        }
    };
    let Some(saved) = kept.stack else {
        eye.discard(host);
        return Some(());
    };
    let Some(stack) = ItemStack::from_saved_nbt(&*host, &saved) else {
        log::debug!("{KIND}: the game does not know what it holds, so it stays");
        return None;
    };
    let ended = host.transaction(|host, _| {
        let dropped = match level.spawn_item(host, x, y, z, stack, 0) {
            Ok(Some(dropped)) => dropped,
            other => return Err(format!("{other:?}")),
        };
        if eye.discard(host) {
            return Ok(());
        }
        dropped.discard(host);
        Err("it does not go".to_owned())
    });
    if let Err(why) = &ended {
        log::debug!("{KIND} does not end at {:?}: {why}", [x, y, z]);
    }
    ended.ok()
}

/// `/kill` only says that it killed an entity of a mod, by a sound of dying where that is.
pub fn vanilla_game_event(host: &mut dyn ServerHost, event: &VanillaGameEventEvent<'_>) {
    if event.event != "minecraft:entity_die" || event.cause.is_some() {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let [low, high] = [-SIZE, SIZE].map(|by| event.pos.map(|at| at + by));
    for entity in level.entities_in(&*host, low, high).unwrap_or_default() {
        let kind = entity.kind(&*host).map(|kind| kind.id(&*host) == KIND);
        if kind == Some(true) && entity.position(&*host) == Some(event.pos) {
            end(host, entity);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_holds_is_read_as_it_was_written() {
        let codec = KEPT.codec.as_ref().unwrap();
        let mut stack = Compound::new();
        stack.insert("id".into(), Tag::String(KIND.into()));
        let kept = Kept {
            stack: Some(stack),
            turned: [-135.5, 90.0],
        };
        for kept in [kept, Kept::default()] {
            let saved = (codec.encode)(&kept).unwrap();
            assert_eq!((codec.decode)(&saved).unwrap(), kept);
        }
        let odd = [(STACK.into(), Tag::Int(3))].into_iter().collect();
        assert_eq!((codec.decode)(&odd).unwrap(), Kept::default());
    }
}
