//! The mini me (`EntityMiniMe`): what it keeps, and its tick. What it does is in `mini_me_ai`, whose
//! face it has in `mini_me_skin`.
//!
//! The engine's living type is a copy of the wolf, as the luggage's is: its own goals and the clicks on
//! it are taken away, and it is never tame, so its owner is ours alone.

use mod_api::*;
use ox::egg::mini_me::{Profile, rest};

use super::golden_egg::{read_owner, write_owner};
use super::{mini_me_ai, mini_me_skin, mini_me_steps};
use crate::paint::paint_brush::number;

pub const KIND: &str = "openblocks:mini_me";
const NAME: &str = "mini_me";
const WOLF: &str = "minecraft:wolf";
const HEALTH: f64 = 10.0;
/// The most a wild wolf has.
const WOLFS_HEALTH: f32 = 8.0;
const SPEED: f64 = 0.3;
const COOLDOWN: &str = "pickupCooldown";
const ASKED: &str = "ownerName";
const FULLER: &str = "health";

/// What is saved of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub owner: Option<Profile>,
    /// The ticks until it lifts its owner again.
    pub cooldown: i32,
    /// The name of the player it will belong to, while the game looks for that player.
    pub asked: Option<String>,
    /// Its health while that is more than a wolf can have: the game cuts it when it loads one.
    pub fuller: Option<f32>,
}

fn read(saved: &Compound) -> Kept {
    let name = |key: &str| match saved.get(&key.into()) {
        Some(Tag::String(name)) => name.to_string().ok(),
        _ => None,
    };
    let owner = read_owner(saved);
    Kept {
        // The original's oldest form: a name, which the game looks up.
        asked: name(ASKED).or_else(|| name("owner").filter(|_| owner.is_none())),
        owner,
        cooldown: number(saved, COOLDOWN).unwrap_or(0).max(0),
        fuller: match saved.get(&FULLER.into()) {
            Some(Tag::Float(health)) => Some(f32::from_bits(*health)),
            _ => None,
        },
    }
}

fn write(kept: &Kept) -> Compound {
    let mut saved = Compound::new();
    if let Some(owner) = &kept.owner {
        write_owner(&mut saved, owner);
    }
    saved.insert(COOLDOWN.into(), Tag::Int(kept.cooldown));
    if let Some(name) = &kept.asked {
        saved.insert(ASKED.into(), Tag::String(name.as_str().into()));
    }
    if let Some(health) = kept.fuller {
        saved.insert(FULLER.into(), Tag::Float(health.to_bits()));
    }
    saved
}

static KEPT: AttachmentType<Kept> = AttachmentType {
    namespace: "openblocks",
    name: "mini_me",
    default: Kept::default,
    codec: Some(AttachmentCodec {
        encode: |kept| Ok(write(kept)),
        decode: |saved| Ok(read(saved)),
    }),
    copy_on_death: false,
    sync: false,
};

/// What it is doing. Never saved, as in the original.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mind {
    age: i32,
    was_ridden: bool,
    will: mini_me_ai::Will,
    walk: mini_me_steps::Walk,
}

static MIND: AttachmentType<Mind> = AttachmentType {
    namespace: "openblocks",
    name: "mini_me_mind",
    default: Mind::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

fn holder(mob: EntityRef) -> Holder {
    Holder::Entity(mob.id())
}

pub fn change(host: &mut dyn ServerHost, mob: EntityRef, change: impl FnOnce(&mut Kept)) {
    let Ok(was) = KEPT.get(host.attachments(), holder(mob)) else {
        return;
    };
    let mut now = was.clone();
    change(&mut now);
    if now != was
        && let Err(error) = KEPT.set(host.attachments(), holder(mob), now)
    {
        log::error!("{KIND}: what it keeps cannot be written: {error:?}");
    }
}

struct MiniMe;

#[mod_api::horizon_part]
impl EntityPart for MiniMe {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.entity_part(KIND, MiniMe);
    // As in the type's file, whose own values are not live ones.
    let own = vec![
        ("minecraft:max_health".into(), HEALTH),
        ("minecraft:movement_speed".into(), SPEED),
    ];
    if let Err(error) = r.declare_entity_attributes(NAME, WOLF, own) {
        log::error!("{KIND} has no attributes: {error:?}");
    }
}

/// The one that comes out of an egg.
pub fn hatch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    owner: Profile,
) -> Option<()> {
    let id = host.summon(level.dimension_id(), KIND, at, Compound::new());
    let Some(mob) = id.and_then(|id| host.entity(id)) else {
        log::warn!("no mini me comes out of the egg at {at:?}");
        return None;
    };
    let kept = Kept {
        owner: Some(owner),
        ..Kept::default()
    };
    if let Err(error) = KEPT.set(host.attachments(), holder(mob), kept) {
        log::error!("{KIND} has no owner: {error:?}");
    }
    heal(host, mob);
    Some(())
}

/// A wild wolf sets its own greatest health whenever it is made or loaded.
fn harden(host: &mut dyn ServerHost, mob: EntityRef) {
    if let Some(living) = host.living(mob)
        && !living.set_attribute_base(host, "minecraft:max_health", HEALTH)
    {
        log::error!("{KIND} keeps the health of a wolf");
    }
}

/// A new one has all its health.
fn heal(host: &mut dyn ServerHost, mob: EntityRef) {
    harden(host, mob);
    if let Some(living) = host.living(mob) {
        living.set_health(host, HEALTH as f32);
    }
}

/// One the egg did not make has what `/summon` was told in the original's own words, or nothing.
fn first_owner(host: &mut dyn ServerHost, mob: EntityRef) {
    let known = KEPT.get_existing(host.attachments(), holder(mob));
    if matches!(known, Ok(None)) {
        let told = mob.nbt(host).unwrap_or_default();
        if let Err(error) = KEPT.set(host.attachments(), holder(mob), read(&told)) {
            log::error!("{KIND} has no owner: {error:?}");
        }
        let health = host.living(mob).and_then(|living| living.health(&*host));
        if health == Some(WOLFS_HEALTH) {
            heal(host, mob);
        }
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let (mob, living) = (host.mob(entity)?, host.living(entity)?);
    let mut mind = MIND.get(host.attachments(), holder(entity)).ok()?;
    if mind.age == 0 {
        mob.set_persistence_required(host);
        harden(host, entity);
        first_owner(host, entity);
        let kept = KEPT.get(host.attachments(), holder(entity)).ok()?;
        if let Some(health) = kept.fuller
            && living.health(&*host) == Some(WOLFS_HEALTH)
        {
            living.set_health(host, health);
        }
    }
    mind.age = mind.age.wrapping_add(1).max(1);
    let is_ridden = !entity.passengers(&*host)?.is_empty();
    let was_ridden = std::mem::replace(&mut mind.was_ridden, is_ridden);
    let health = living.health(&*host);
    change(host, entity, |kept| {
        kept.fuller = health.filter(|health| *health > WOLFS_HEALTH);
        kept.cooldown = rest(kept.cooldown, was_ridden, is_ridden);
    });
    mini_me_skin::look_up(host, entity);
    let kept = KEPT.get(host.attachments(), holder(entity)).ok()?;
    mini_me_skin::tell(host, entity, &kept);
    if living.alive(&*host) != Some(false) {
        mini_me_steps::tick(host, entity, &mut mind.walk);
        mini_me_ai::tick(host, entity, mob, mind.age, &kept, &mut mind.will);
    }
    let _ = MIND.set(host.attachments(), holder(entity), mind);
    None
}

/// The original's has no click of its own: only a name tag and a lead do something.
pub fn entity_interact(
    host: &HostSide<'_>,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != KIND {
        return None;
    }
    let reads: &dyn Host = match host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let entity = reads.entity(event.entity as u32)?;
    let leash = entity.leash_holder(reads);
    let is_tied = leash.is_some_and(|leash| leash != LeashHolder::Unleashed);
    let held = event.stack.map(|stack| stack.item().id(reads));
    let is_games = matches!(
        held.as_deref(),
        Some("minecraft:name_tag" | "minecraft:lead")
    );
    if is_tied || is_games {
        return None;
    }
    Some(InteractionResult::Pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_comes_back_from_the_save() {
        let kept = Kept {
            owner: Some(Profile {
                id: 99,
                name: Some("Bob".into()),
            }),
            cooldown: 1200,
            asked: Some("Alice".into()),
            fuller: Some(9.5),
        };
        assert_eq!(read(&write(&kept)), kept);
        assert_eq!(read(&Compound::new()), Kept::default());
    }

    #[test]
    fn reads_the_originals_words() {
        let mut told = Compound::new();
        told.insert("owner".into(), Tag::String("Notch".into()));
        told.insert(COOLDOWN.into(), Tag::Int(-3));
        let kept = read(&told);
        assert_eq!((kept.asked.as_deref(), kept.cooldown), (Some("Notch"), 0));
        let id = "d4d119aa-d410-488a-8734-0053577d4a1a";
        told.insert("OwnerUUID".into(), Tag::String(id.into()));
        assert_eq!(read(&told).owner, Some(Profile::nobody()));
        assert_eq!(read(&told).asked, None);
    }

    #[test]
    fn the_type_file_has_the_originals_numbers() {
        let file =
            include_str!("../../../content/data/openblocks/horizon/entity_type/mini_me.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        let of = |name: &str| file[name].as_f64();
        assert_eq!((of("width"), of("height")), (Some(0.6), Some(0.95)));
        assert_eq!(of("passenger_attachments"), Some(1.1));
        let own = &file["attributes"];
        assert_eq!(own["minecraft:max_health"].as_f64(), Some(HEALTH));
        assert_eq!(own["minecraft:movement_speed"].as_f64(), Some(SPEED));
        assert_eq!(file["template"].as_str(), Some(WOLF));
        // `getSoundPitch` of a child, and `getSoundVolume`, which only a wolf has lower.
        let sounds = &file["sounds"];
        assert_eq!(sounds["voice_pitch"].as_f64(), Some(1.5));
        assert_eq!(sounds["volume"].as_f64(), Some(1.0));
    }
}
