//! Whose face a mini me has (`EntityMiniMe.getLocationSkin`, `EntityMiniMeRenderer`), and the name
//! tag that gives it another owner (`EntityMiniMe.setCustomNameTag`).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::egg::mini_me::{Profile, parsed, written};
use ox::egg::mini_me_model::{Pose, parts, tipped};
use ox::egg::mini_me_skin::{Skin, default_skin};
use rekkit_hooks::model_box::ModelBox;

use super::mini_me::{KIND, Kept, change};

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];
const TEXTURE: [f32; 2] = [64.0, 64.0];
const IS_SLIM: &str = "openblocks:slim";
const IS_RIDDEN: &str = "openblocks:ridden";
const FACE: &str = "openblocks:skin";
const WHITE: u32 = 0x00FF_FFFF;
/// Hurt: the original lays red over it.
const RED: u32 = 0x00FF_9999;

// ---- its owner, for the clients --------------------------------------------

static OWNER: AttachmentType<Option<u128>> = AttachmentType {
    namespace: "openblocks",
    name: "mini_me_owner",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |owner| {
            let mut told = Compound::new();
            if let Some(owner) = owner {
                told.insert("id".into(), Tag::String(written(*owner).as_str().into()));
            }
            Ok(told)
        },
        decode: |told| {
            Ok(match told.get(&"id".into()) {
                Some(Tag::String(id)) => parsed(&id.to_string_lossy()),
                _ => None,
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

pub fn tell(host: &mut dyn ServerHost, mob: EntityRef, kept: &Kept) {
    let owner = kept.owner.as_ref().map(|owner| owner.id);
    let holder = Holder::Entity(mob.id());
    let told = OWNER.get_existing(host.attachments(), holder);
    if !matches!(told, Ok(Some(told)) if told == owner)
        && let Err(error) = OWNER.set(host.attachments(), holder, owner)
    {
        log::warn!("{KIND}: its owner is not told: {error:?}");
    }
}

pub fn player_name_entity(host: &mut dyn ServerHost, event: &PlayerNameEntityEvent<'_>) {
    let Some(mob) = host.entity(event.entity_id) else {
        return;
    };
    if mob.kind(&*host).is_none_or(|kind| kind.id(&*host) != KIND) {
        return;
    }
    let name = event.entity_name.to_string();
    change(host, mob, |kept| {
        if !kept.owner.as_ref().is_some_and(|old| old.is_named(&name)) {
            // The original's game stands still while it asks; here it has no owner for so long.
            kept.owner = None;
            kept.asked = Some(name);
        }
    });
}

/// Gives it the owner it was named after, once the game knows who that is.
pub fn look_up(host: &mut dyn ServerHost, mob: EntityRef) {
    let mut asked = None;
    change(host, mob, |kept| asked.clone_from(&kept.asked));
    let Some(name) = asked else {
        return;
    };
    let online = host
        .players()
        .server_players()
        .into_iter()
        .find_map(|player| {
            let own = player.name(&*host)?;
            let found = own.to_lowercase() == name.to_lowercase();
            found.then(|| Profile {
                id: player.uuid(),
                name: Some(own),
            })
        });
    let owner = match online {
        Some(owner) => Some(owner),
        None => match host.profiles().resolve_name(&name) {
            ProfileResolution::Done(found) => found.map(|found| Profile {
                id: found.uuid,
                name: Some(found.name),
            }),
            _ => return,
        },
    };
    change(host, mob, |kept| {
        kept.asked = None;
        kept.owner = owner;
    });
}

// ---- the skins of this window ----------------------------------------------

/// The skins of the players that are or were there.
static SKINS: LazyLock<Mutex<HashMap<u128, Skin>>> = LazyLock::new(Mutex::default);

fn skins() -> MutexGuard<'static, HashMap<u128, Skin>> {
    SKINS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn left_the_world() {
    skins().clear();
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let Some(listed) = host.client_session().client_player_skins() else {
        return;
    };
    let mut skins = skins();
    for one in listed.entries {
        let skin = Skin {
            texture: one.skin,
            slim: one.slim,
        };
        skins.insert(one.uuid, skin);
    }
}

// ---- its body --------------------------------------------------------------

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.into(), Arc::new(Body));
}

pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    event.modifiers.register(KIND.into(), Arc::new(Told));
}

/// Hands the renderer what it cannot ask for.
struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let told = host.query(&OWNER).map_err(|error| format!("{error:?}"))?;
        let owner = told.get(AttachmentHolder::Entity(entity));
        let owner = owner.ok().flatten().flatten();
        let known = owner.and_then(|owner| skins().get(&owner).cloned());
        let skin = known.unwrap_or_else(|| default_skin(owner));
        let riders = entity.passengers(host).unwrap_or_default();
        values.set(FACE, Tag::String(skin.texture.as_str().into()));
        values.set(IS_SLIM, Tag::Byte(skin.slim.into()));
        values.set(IS_RIDDEN, Tag::Byte((!riders.is_empty()).into()));
        Ok(())
    }
}

struct Body;

impl EntityRenderer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = &entity.living else {
            return Err(format!("{KIND} is not drawn as a living entity"));
        };
        let is = |key: &str| entity.values.get(key) == Some(&Tag::Byte(1));
        let skin = match entity.values.get(FACE) {
            Some(Tag::String(skin)) => skin.to_string_lossy().to_string(),
            _ => default_skin(None).texture,
        };
        let pose = Pose {
            walked: living.walk_animation_pos,
            walks: living.walk_animation_speed,
            age: entity.age,
            yaw: living.y_rot,
            pitch: living.x_rot,
            ridden: is(IS_RIDDEN),
        };
        let tint = if living.has_red_overlay { RED } else { WHITE };
        draw.rotate_about(Y, 180.0 - living.body_rot, [0.0; 3]);
        draw.rotate_about(Z, tipped(living.death_time), [0.0; 3]);
        // The model is made upside down, its root 24 pixels over the ground.
        draw.rotate_about(Z, 180.0, [0.0; 3]);
        draw.translate([0.0, -1.501, 0.0]);
        for part in parts(pose, is(IS_SLIM)) {
            let (size, down) = part.child();
            draw.push();
            draw.scale([size; 3]);
            draw.translate([0.0, down / 16.0, 0.0]);
            draw.translate(part.hangs_at.map(|c| c / 16.0));
            for (axis, turn) in [(Z, 2), (Y, 1), (X, 0)] {
                draw.rotate_about(axis, part.turned[turn].to_degrees(), [0.0; 3]);
            }
            let shape = ModelBox {
                texture: TEXTURE,
                ..ModelBox::new(part.at, part.size, part.offset)
            };
            for (corners, uv) in shape.quads() {
                let corners = corners.map(|corner| part.widened(corner));
                if !draw.quad(&skin, corners, uv, tint) {
                    draw.pop();
                    return Err(format!("no texture {skin}"));
                }
            }
            draw.pop();
        }
        Ok(())
    }
}
