use std::collections::HashMap;

use blood_rust::demon::stats::{DEMONS, Demon, Drop, Melee};
use mod_api::*;
use rekkit_hooks::game::{Stack, seen};
use rekkit_hooks::{Game, bridge};

use super::network::GREY;

const CRYSTAL: &str = "blood_rust:demon_crystal";
const WATER: &str = "minecraft:water";

const DEMON_ID: &str = "demon_id";
const DEMON_OWNER: &str = "demon_owner";
const DEMON_OWNER_NAME: &str = "demon_owner_name";
const CUSTOM_NAME: &str = "minecraft:custom_name";

#[derive(Clone, Default)]
pub(super) struct Kept {
    pub owner: Option<(u128, String)>,
    pub sitting: bool,

    pub no_crystal: bool,

    pub portal: Option<[i32; 3]>,
}

static KEPT: AttachmentType<Kept> = AttachmentType {
    namespace: "blood_rust",
    name: "demon",
    default: Kept::default,
    codec: Some(AttachmentCodec {
        encode: |kept| {
            let mut nbt = Compound::default();
            if let Some((owner, name)) = &kept.owner {
                let owner = owner.to_string();
                nbt.insert("owner".into(), Tag::String(owner.as_str().into()));
                nbt.insert("owner_name".into(), Tag::String(name.as_str().into()));
            }
            nbt.insert("sitting".into(), Tag::Byte(kept.sitting.into()));
            nbt.insert("no_crystal".into(), Tag::Byte(kept.no_crystal.into()));
            if let Some(portal) = kept.portal {
                nbt.insert("portal".into(), Tag::IntArray(portal.to_vec()));
            }
            Ok(nbt)
        },
        decode: |nbt| {
            let text = |key: &str| match nbt.get(&key.into()) {
                Some(Tag::String(text)) => Some(text.to_string_lossy().to_string()),
                _ => None,
            };
            let flag = |key: &str| matches!(nbt.get(&key.into()), Some(Tag::Byte(1)));
            Ok(Kept {
                owner: text("owner")
                    .and_then(|owner| owner.parse().ok())
                    .map(|owner| (owner, text("owner_name").unwrap_or_default())),
                sitting: flag("sitting"),
                no_crystal: flag("no_crystal"),
                portal: match nbt.get(&"portal".into()) {
                    Some(Tag::IntArray(portal)) => portal.to_vec().try_into().ok(),
                    _ => None,
                },
            })
        },
    }),
    copy_on_death: false,

    sync: true,
};

pub(super) fn kept<S: AttachmentStore + ?Sized>(host: &mut S, entity: u32) -> Kept {
    KEPT.get_existing(host, Holder::Entity(entity))
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub(super) fn keep(host: &mut dyn ServerHost, entity: u32, kept: Kept) {
    if let Err(error) = KEPT.set(host, Holder::Entity(entity), kept) {
        log::error!("a demon's owner was not saved: {error:?}");
    }
}

pub(super) fn tame(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    demon: &Demon,
    owner: (u128, String),
    sitting: bool,
) {
    let old = kept(host, entity.id());
    let new = Kept {
        owner: Some(owner),
        sitting,
        ..old
    };
    keep(host, entity.id(), new);
    if let Some(living) = host.living(entity) {
        let health = f64::from(demon.health[1]);
        living.set_attribute_base(host, "minecraft:max_health", health);
        if let Melee::Fixed { tamed, .. } = demon.melee {
            living.set_attribute_base(host, "minecraft:attack_damage", f64::from(tamed));
        }
    }
}

const REACH: f64 = 5.0;

fn demon_named(java_id: &str) -> Option<&'static Demon> {
    DEMONS
        .iter()
        .find(|demon| demon.java_id == java_id && matches!(demon.drop, Drop::Crystal))
}

pub(super) fn owner_of(host: &mut dyn ServerHost, entity: EntityRef) -> Option<u128> {
    kept(host, entity.id()).owner.map(|(owner, _)| owner)
}

pub(super) fn forgo_crystal(host: &mut dyn ServerHost, entity: u32) {
    let old = kept(host, entity);
    if !old.no_crystal {
        let new = Kept {
            no_crystal: true,
            ..old
        };
        keep(host, entity, new);
    }
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(demon) = event
        .kind
        .strip_prefix("blood_rust:")
        .and_then(|name| DEMONS.iter().find(|demon| demon.name == name))
        .filter(|demon| matches!(demon.drop, Drop::Crystal))
    else {
        return;
    };
    let kept = kept(host, event.entity);
    if kept.no_crystal {
        if !demon.is_grunt() {
            event.drops.clear();
        }
        return;
    }
    event.drops.clear();
    if let Some(entity) = host.entity(event.entity)
        && let Some(at) = entity.position(&*host)
        && let Some(crystal) = crystal_of(host, entity, demon, kept.owner)
    {
        event
            .drops
            .push(ItemDrop::new(crystal, at, [0.0, 0.2, 0.0], 10));
    }
}

fn crystal_of(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    demon: &Demon,
    owner: Option<(u128, String)>,
) -> Option<ItemStack> {
    let mut entries = HashMap::from([(DEMON_ID.to_owned(), demon.java_id.to_owned())]);
    if let Some((owner, name)) = owner
        && host.entity_by_uuid(EntityUuid(owner)).is_some()
    {
        entries.insert(DEMON_OWNER.to_owned(), owner.to_string());
        entries.insert(DEMON_OWNER_NAME.to_owned(), name);
    }
    let mut crystal = Game::new(&mut *host)?.engine(&Stack {
        item: CRYSTAL.into(),
        count: 1,
        damage: 0,
        extra: None,
    })?;
    bridge::set_custom_data(&mut crystal, &entries, None);
    if let Ok(Some(name)) = entity.custom_name(&*host)
        && let Ok(name) = host.text_to_nbt(&name)
    {
        let mut patch = Compound::default();
        patch.insert(CUSTOM_NAME.into(), name);
        if let Err(error) = crystal.apply_components(&patch) {
            log::error!("a demon crystal was not named: {error:?}");
        }
    }
    Some(crystal)
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if seen(host, event.stack).item != CRYSTAL {
        return;
    }
    let line = Text::translate("tooltip.blood_rust.demon_crystal", Vec::new());
    event.lines.push((line, GREY));
    if let Some(name) = bridge::custom_data(event.stack).remove(DEMON_OWNER_NAME) {
        let line = Text::translate("tooltip.blood_rust.demon_owner", vec![Text::literal(name)]);
        event.lines.push((line, GREY));
    }
}

struct Crystal;

#[mod_api::horizon_part]
impl ItemPart for Crystal {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || game.item_id(event.stack.item()) != CRYSTAL {
            return None;
        }
        let [eye, look] = game.sight()?;
        let to: [f64; 3] = std::array::from_fn(|a| eye[a] + look[a] * REACH);
        let hit = game
            .level
            .clip(
                &*game.host,
                eye,
                to,
                ClipBlock::Outline,
                ClipFluid::SourceOnly,
            )
            .filter(|hit| !hit.miss)?;
        if game.native_block(hit.block) != WATER {
            return None;
        }
        let pos = hit.block.map(f64::from);
        place(&mut game, event.stack, pos).then_some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != CRYSTAL {
            return None;
        }
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        let pos = [
            f64::from(at[0]) + 0.5,
            f64::from(at[1]),
            f64::from(at[2]) + 0.5,
        ];
        place(&mut game, event.stack, pos)
            .then(|| game.answer())
            .flatten()
    }
}

fn place(game: &mut Game<'_>, stack: &mod_api::ItemStack, pos: [f64; 3]) -> bool {
    let data = bridge::custom_data(stack);
    let Some(demon) = data.get(DEMON_ID).and_then(|id| demon_named(id)) else {
        return false;
    };

    let owner = data
        .get(DEMON_OWNER)
        .and_then(|owner| owner.parse::<u128>().ok())
        .filter(|owner| game.host.entity_by_uuid(EntityUuid(*owner)).is_some());
    let creative = game.is_creative();
    if !creative && !game.consume_held() {
        return false;
    }
    let dimension = game.level.dimension_id();
    let spawned = game
        .host
        .summon(
            dimension,
            &format!("blood_rust:{}", demon.name),
            pos,
            Compound::default(),
        )
        .and_then(|body| game.host.entity(body));
    let Some(entity) = spawned else {
        if !creative {
            let held = game.stack(stack);
            game.set_held(&held);
        }
        return false;
    };
    if let Some(owner) = owner {
        let name = data.get(DEMON_OWNER_NAME).cloned().unwrap_or_default();
        tame(game.host, entity, demon, (owner, name), false);
    }
    let name = stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&CUSTOM_NAME.into()).cloned());
    if let Some(name) = name
        && let Ok(Some(name)) = game.host.text_from_nbt(&name)
        && let Err(error) = entity.set_custom_name(game.host, Some(name))
    {
        log::error!("a crystal's demon was not named: {error:?}");
    }
    true
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(CRYSTAL);
    r.item_part(key, Crystal);
}
