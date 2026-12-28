//! The soul shard item.

use std::collections::HashMap;
use std::sync::OnceLock;

use mod_api::*;
use rekkit_hooks::bridge;
use souls::shard::{self as rules, Home, Soul};

use crate::settings;

const ID: &str = "soul_shards:soul_shard";
const SPAWNER: &str = "minecraft:spawner";
const HOME_NETHER: &str = "soul_shards:home_nether";
const HOME_END: &str = "soul_shards:home_end";
const GIVES_SOULS: &str = "soul_shards:gives_souls";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const MOB: &str = "mobtype";
const SPECIAL: &str = "specialmob";
const GREY: u32 = 0xAA_AAAA;

static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Attaches this module's parts.
pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    ITEM.get_or_init(|| item);
    r.item_part(item, Shard);
}

/// The mob a shard holds, `None` while it is untyped.
pub fn read(stack: &ItemStack) -> Option<Soul> {
    soul_in(&bridge::custom_data(stack))
}

fn soul_in(data: &HashMap<String, String>) -> Option<Soul> {
    let mob = data.get(MOB).filter(|mob| !mob.is_empty())?;
    let flag = data.get(SPECIAL).and_then(|flag| flag.parse::<i64>().ok());
    Some(Soul {
        mob: mob.clone(),
        special: flag.is_some_and(|flag| flag != 0),
    })
}

/// A shard of `soul` with this many souls.
pub fn stack_of(soul: &Soul, souls: u32) -> Option<ItemStack> {
    let mut stack = ItemStack::new(*ITEM.get()?, 1)?;
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data_of(soul)));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("{ID}: its mob was not written: {error:?}");
        return None;
    }
    stack.set_damage(rules::damage(souls).unsigned_abs());
    Some(stack)
}

fn data_of(soul: &Soul) -> Compound {
    let mut data = Compound::default();
    data.insert(MOB.into(), Tag::String(soul.mob.as_str().into()));
    if soul.special {
        data.insert(SPECIAL.into(), Tag::Byte(1));
    }
    data
}

/// Where the mob's shard fills a cage below tier 4, by the entity type tags.
pub fn home(host: &dyn Host, soul: &Soul) -> Home {
    let tagged = |tag| host.entity_type_in_tag(soul.kind(), tag);
    if tagged(HOME_NETHER) {
        Home::Nether
    } else if tagged(HOME_END) {
        Home::End
    } else if tagged(GIVES_SOULS) {
        Home::Elsewhere
    } else {
        Home::None
    }
}

/// The stack's damage as the rules take it.
fn damage(stack: &ItemStack) -> i32 {
    i32::try_from(stack.damage()).unwrap_or(i32::MAX)
}

/// The translation key of an entity type's name.
fn name_key(kind: &str) -> String {
    format!("entity.{}", kind.replacen(':', ".", 1))
}

/// Whether the shard takes a spawner of `kind`: its base mob's, or its special form's own.
fn takes(soul: &Soul, kind: &str) -> bool {
    rules::absorbs(soul, kind) || soul.kind() == kind
}

/// The mob a spawner's saved data makes next.
fn spawner_mob(data: &Compound) -> Option<String> {
    let Some(Tag::Compound(next)) = data.get(&"SpawnData".into()) else {
        return None;
    };
    let Some(Tag::Compound(entity)) = next.get(&"entity".into()) else {
        return None;
    };
    match entity.get(&"id".into()) {
        Some(Tag::String(id)) => Some(String::from_utf16_lossy(&id.0)),
        _ => None,
    }
}

struct Shard;

#[mod_api::horizon_part]
impl ItemPart for Shard {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(soul) = read(event.stack) {
            let name = Text::translate(name_key(soul.kind()), Vec::new());
            event.lines.push((name, GREY));
        }
        for line in rules::tooltip(None, rules::souls(damage(event.stack))) {
            event.lines.push((Text::literal(line), GREY));
        }
    }

    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }

    /// The click always counts as not handled, as the original's does.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            absorb(host, event);
        }
        None
    }
}

/// A typed shard on a spawner of its mob: the spawner goes and the shard gains souls.
fn absorb(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<()> {
    let soul = read(event.stack)?;
    let dimension = host.dimension();
    let level = host.level(dimension)?;
    if level.block(&*host, event.pos)?.id(&*host) != SPAWNER {
        return None;
    }
    let data = host.block_entity(level, event.pos)?.data(&*host)?;
    if !takes(&soul, &spawner_mob(&data)?) {
        return None;
    }
    match level.destroy_block(host, event.pos, false, None, false) {
        Ok(Some(_)) => {}
        Ok(None) => return None,
        Err(error) => {
            log::error!("{ID}: the spawner was not removed: {error:?}");
            return None;
        }
    }
    if host.player(event.player)?.is_creative(&*host) == Some(true) {
        return None;
    }
    let gained = u32::try_from(settings::between_tiers()).unwrap_or(0);
    let mut stack = event.stack.clone();
    stack.set_damage(rules::add(damage(event.stack), gained).unsigned_abs());
    let slot = match event.hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    let entity = level.entity_by_uuid(&*host, EntityUuid(event.player))?;
    let living = host.living(entity)?;
    if let Err(error) = living.set_equipment(host, slot, Some(stack)) {
        log::error!("{ID}: the souls were not added: {error:?}");
    }
    Some(())
}

/// Vanilla's anvil merges two of a damageable item without asking the item: no result for a shard
/// with anything beside it. Alone it can be renamed.
pub fn anvil_update(_: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
    if event.update.right.is_some() && ITEM.get() == Some(&event.update.left.item()) {
        return Flow::Cancel;
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn a_shard_without_a_mob_is_untyped() {
        assert_eq!(soul_in(&data(&[])), None);
        assert_eq!(soul_in(&data(&[(MOB, "")])), None);
        assert_eq!(soul_in(&data(&[(SPECIAL, "1")])), None);
    }

    #[test]
    fn what_is_written_is_read_back() {
        for kind in [
            "minecraft:pig",
            "minecraft:skeleton",
            "minecraft:wither_skeleton",
            "minecraft:zombie_villager",
        ] {
            let soul = Soul::of_kill(kind);
            assert_eq!(soul_in(&bridge::nbt(&data_of(&soul))), Some(soul));
        }
    }

    #[test]
    fn a_name_key_is_the_entity_types() {
        assert_eq!(
            name_key("minecraft:cave_spider"),
            "entity.minecraft.cave_spider"
        );
    }

    #[test]
    fn a_special_shard_takes_both_spawners() {
        let wither = Soul::of_kill("minecraft:wither_skeleton");
        assert!(takes(&wither, "minecraft:skeleton"));
        assert!(takes(&wither, "minecraft:wither_skeleton"));
        assert!(!takes(&wither, "minecraft:zombie"));
        let plain = Soul::of_kill("minecraft:skeleton");
        assert!(!takes(&plain, "minecraft:wither_skeleton"));
    }

    #[test]
    fn a_spawners_mob_is_its_next_spawn() {
        let mut entity = Compound::default();
        entity.insert("id".into(), Tag::String("minecraft:pig".into()));
        let mut next = Compound::default();
        next.insert("entity".into(), Tag::Compound(entity));
        let mut spawner = Compound::default();
        assert_eq!(spawner_mob(&spawner), None);
        spawner.insert("SpawnData".into(), Tag::Compound(next));
        assert_eq!(spawner_mob(&spawner).as_deref(), Some("minecraft:pig"));
    }
}
