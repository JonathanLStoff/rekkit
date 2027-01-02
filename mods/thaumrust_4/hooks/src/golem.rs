mod act;
mod bell;
mod essentia;
mod fish;
mod hunt;
mod liquid;
mod render;
mod use_item;
mod work;

use std::collections::HashMap;

use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use rekkit_hooks::game::Stack as Engine;
use tc::golem::{Core, Golem, Material, Side, Stack, Upgrade};

pub(super) const PREFIX: &str = "thaumrust_4:";
const SUFFIX: &str = "_golem";
const BELL: &str = "thaumrust_4:golemancers_bell";
const CORE_PREFIX: &str = "thaumrust_4:golem_core_";
const UPGRADE_PREFIX: &str = "thaumrust_4:golem_upgrade_";
const NAMES: [&str; 8] = [
    "straw", "wood", "tallow", "clay", "flesh", "stone", "iron", "thaumium",
];
const CORE_NAMES: [&str; 12] = [
    "fill",
    "empty",
    "gather",
    "harvest",
    "guard",
    "decanting",
    "alchemy",
    "chop",
    "use",
    "butcher",
    "sorting",
    "fishing",
];
const UPGRADE_NAMES: [&str; 6] = ["air", "earth", "fire", "water", "order", "entropy"];
const DATA: &str = "golem";
const MAX_HEALTH: &str = "minecraft:max_health";
const SPEED: &str = "minecraft:movement_speed";
const ARMOUR: &str = "minecraft:armor";
const SIDES: [Side; 6] = [
    Side::Down,
    Side::Up,
    Side::North,
    Side::South,
    Side::West,
    Side::East,
];

fn name_of(material: Material) -> &'static str {
    NAMES[usize::from(material.ordinal())]
}

fn item_of(material: Material) -> String {
    format!("{PREFIX}{}{SUFFIX}", name_of(material))
}

pub(super) fn material(kind: &str) -> Option<Material> {
    let name = kind.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let index = NAMES.iter().position(|n| *n == name)?;
    Material::from_ordinal(index as u8)
}

fn core_of(item: &str) -> Option<Core> {
    let name = item.strip_prefix(CORE_PREFIX)?;
    let index = CORE_NAMES.iter().position(|n| *n == name)?;
    Core::from_meta(index as u8)
}

fn upgrade_of(item: &str) -> Option<Upgrade> {
    let name = item.strip_prefix(UPGRADE_PREFIX)?;
    let index = UPGRADE_NAMES.iter().position(|n| *n == name)?;
    Upgrade::from_meta(index as u8)
}

static GOLEM: AttachmentType<Golem> = AttachmentType {
    namespace: "thaumrust_4",
    name: "golem",
    default: Golem::default,
    codec: Some(AttachmentCodec {
        encode: |golem| {
            let mut nbt = Compound::default();
            let text = ::serde_json::to_string(golem).unwrap_or_default();
            nbt.insert(DATA.into(), Tag::String(text.as_str().into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let text = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy().to_string(),
                _ => String::new(),
            };
            Ok(::serde_json::from_str(&text).unwrap_or_default())
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub(super) fn golem<S: AttachmentStore + ?Sized>(host: &mut S, entity: u32) -> Golem {
    GOLEM
        .get_existing(host, Holder::Entity(entity))
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub(super) fn keep(host: &mut dyn ServerHost, entity: u32, golem: Golem) {
    if let Err(error) = GOLEM.set(host, Holder::Entity(entity), golem) {
        log::error!("thaumrust_4: a golem was not saved: {error:?}");
    }
}

pub fn register(r: &mut dyn Registrar) {
    for material in Material::ALL {
        let name = format!("{}{SUFFIX}", name_of(material));
        if let Err(error) = r.declare_entity_attributes(&name, "minecraft:zombie", Vec::new()) {
            log::error!("thaumrust_4:{name}: {error:?}");
        }
        let key = r.item_key(&item_of(material));
        r.item_part(key, Placer(material));
    }
    let bell = r.item_key(BELL);
    r.item_part(bell, bell::Bell);
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    render::register(event);
}

pub fn join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    let Some(material) = material(event.kind) else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(mob), Some(living)) = (host.mob(entity), host.living(entity)) else {
        return;
    };
    let stats = material.stats();
    living.set_attribute_base(host, MAX_HEALTH, f64::from(stats.health));
    living.set_attribute_base(host, ARMOUR, f64::from(stats.armour));
    living.set_attribute_base(host, SPEED, stats.speed);
    for goal in mob.goals(host).unwrap_or_default() {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }
    let mut golem = golem(host, event.entity);
    if golem.material != material {
        golem.material = material;
        keep(host, event.entity, golem);
    }
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if material(event.kind).is_some() {
        work::tick(host, event.entity);
    }
}

pub fn forget() {
    work::forget();
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if material(event.kind).is_none() {
        return;
    }
    let golem = golem(host, event.entity);
    let Some(at) = host
        .entity(event.entity)
        .and_then(|entity| entity.position(&*host))
    else {
        return;
    };
    let mut items: Vec<Stack> = golem
        .carried
        .iter()
        .chain(golem.inventory.iter().flatten())
        .cloned()
        .collect();
    items.extend(golem.core.map(|core| Stack {
        id: format!("{CORE_PREFIX}{}", CORE_NAMES[usize::from(core.meta())]),
        count: 1,
        damage: 0,
        extra: String::new(),
    }));
    items.extend(golem.upgrades.iter().flatten().map(|upgrade| Stack {
        id: format!(
            "{UPGRADE_PREFIX}{}",
            UPGRADE_NAMES[usize::from(upgrade_index(*upgrade))]
        ),
        count: 1,
        damage: 0,
        extra: String::new(),
    }));
    event.drops.clear();
    let Some(game) = Game::new(host) else {
        return;
    };
    for stack in items.iter().filter(|s| s.count > 0) {
        let engine = Engine {
            item: stack.id.clone(),
            count: stack.count as u32,
            damage: 0,
            extra: (!stack.extra.is_empty()).then(|| stack.extra.clone()),
        };
        if let Some(item) = game.engine(&engine) {
            event
                .drops
                .push(ItemDrop::new(item, at, [0.0, 0.2, 0.0], 10));
        }
    }
}

fn upgrade_index(upgrade: Upgrade) -> u8 {
    UPGRADE_NAMES
        .iter()
        .position(|name| upgrade_of(&format!("{UPGRADE_PREFIX}{name}")) == Some(upgrade))
        .unwrap_or_default() as u8
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    let _ = material(event.kind)?;
    let stack = event.stack?;
    let id = event.entity as u32;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let item = game.item_id(stack.item());
    if item == BELL {
        let done = if game.is_sneaking() {
            pick_up(&mut game, id)
        } else {
            bell::link(&mut game, id, stack)
        };
        return done.then_some(InteractionResult::Success);
    }
    install(&mut game, id, &item).then_some(InteractionResult::Success)
}

fn pick_up(game: &mut Game<'_>, id: u32) -> bool {
    let Some(entity) = game.host.entity(id) else {
        return false;
    };
    let golem = golem(&mut *game.host, id);
    let Some(mut stack) = game.engine(&Engine {
        item: item_of(golem.material),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return false;
    };
    let Ok(text) = ::serde_json::to_string(&golem) else {
        return false;
    };
    bridge::set_custom_data(&mut stack, &HashMap::from([(DATA.to_owned(), text)]), None);
    let held = game.stack(&stack);
    game.give(&held);
    entity.discard(game.host);
    true
}

fn install(game: &mut Game<'_>, id: u32, item: &str) -> bool {
    let mut golem = golem(game.host, id);
    if let Some(core) = core_of(item) {
        golem.core = Some(core);
    } else if let Some(upgrade) = upgrade_of(item) {
        let slots = golem.upgrade_slots().max(0) as usize;
        if let Some(slot) = golem.upgrades.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(upgrade);
        } else if golem.upgrades.len() < slots {
            golem.upgrades.push(Some(upgrade));
        } else {
            return false;
        }
    } else {
        return false;
    }
    if !game.is_creative() && !game.consume_held() {
        return false;
    }
    keep(game.host, id, golem);
    true
}

struct Placer(Material);

#[mod_api::horizon_part]
impl ItemPart for Placer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        let facing = SIDES
            .into_iter()
            .find(|side| side.offset() == event.face)
            .unwrap_or_default();
        place(&mut game, self.0, at, facing, event.player, event.stack)
            .then(|| game.answer())
            .flatten()
    }
}

fn place(
    game: &mut Game<'_>,
    material: Material,
    at: [i32; 3],
    facing: Side,
    player: u128,
    stack: &ItemStack,
) -> bool {
    let creative = game.is_creative();
    if !creative && !game.consume_held() {
        return false;
    }
    let mut golem = bridge::custom_data(stack)
        .get(DATA)
        .and_then(|text| ::serde_json::from_str::<Golem>(text).ok())
        .unwrap_or_default();
    golem.material = material;
    golem.home = at;
    golem.facing = facing;
    if golem.owner.is_none() {
        golem.owner = Some(player.to_string());
    }
    let dimension = game.level.dimension_id();
    let centre = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]),
        f64::from(at[2]) + 0.5,
    ];
    let spawned = game
        .host
        .summon(dimension, &item_of(material), centre, Compound::default())
        .and_then(|body| game.host.entity(body));
    let Some(entity) = spawned else {
        if !creative {
            let held = game.stack(stack);
            game.give(&held);
        }
        return false;
    };
    keep(game.host, entity.id(), golem);
    true
}
