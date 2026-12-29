//! The soul shard item.

use std::collections::HashMap;
use std::sync::OnceLock;

use mod_api::*;
use rekkit_hooks::bridge;
use souls::shard::{self as rules, Home, Soul};

use crate::{cage, settings};

const ID: &str = "oxidized_shards:soul_shard";
const SPAWNER: &str = "minecraft:spawner";
const HOME_NETHER: &str = "oxidized_shards:home_nether";
const HOME_END: &str = "oxidized_shards:home_end";
pub const GIVES_SOULS: &str = "oxidized_shards:gives_souls";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const MOB: &str = "mobtype";
const SPECIAL: &str = "specialmob";
/// A tooltip line's colour, its opacity in the top byte: without it the line is invisible.
const GREY: u32 = 0xFFAA_AAAA;

static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Attaches this module's parts.
pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    ITEM.get_or_init(|| item);
    r.item_part(item, Shard);
}

/// Whether the stack is a soul shard.
pub fn is_shard(stack: &ItemStack) -> bool {
    ITEM.get() == Some(&stack.item())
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
    if !set_soul(&mut stack, soul) {
        return None;
    }
    stack.set_damage(rules::damage(souls).unsigned_abs());
    Some(stack)
}

/// Types the shard and keeps the rest of it (its name, its souls). False if it was not written.
pub fn set_soul(stack: &mut ItemStack, soul: &Soul) -> bool {
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data_of(soul)));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("{ID}: its mob was not written: {error:?}");
        return false;
    }
    true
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
pub fn damage(stack: &ItemStack) -> i32 {
    i32::try_from(stack.damage()).unwrap_or(i32::MAX)
}

/// The translation key of an entity type's name.
fn name_key(kind: &str) -> String {
    format!("entity.{}", kind.replacen(':', ".", 1))
}

/// The tooltip of a shard with this many souls: its mob's name, if it has one, then the rules' lines.
fn lines(soul: Option<&Soul>, souls: u32) -> Vec<(Text, u32)> {
    let name = soul.map(|soul| Text::translate(name_key(soul.kind()), Vec::new()));
    let rest = rules::tooltip(souls).into_iter().map(Text::literal);
    name.into_iter()
        .chain(rest)
        .map(|line| (line, GREY))
        .collect()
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
    // The two refusals below are for the crafting grid and the grindstone. An anvil asks neither:
    // it combines two shards by vanilla's rule, as the original's did.

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let souls = rules::souls(damage(event.stack));
        event.lines.extend(lines(read(event.stack).as_ref(), souls));
    }

    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }

    /// A click that fills a cage is used; any other, on a spawner too, counts as not handled, as in
    /// the original.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                if let Some((soul, tier)) = filling(&*host, event) {
                    return fill_cage(host, event, &soul, tier)
                        .then_some(InteractionResult::Consume);
                }
                absorb(host, event);
                None
            }
            HostSide::Client(host) => filling(&*host, event).map(|_| InteractionResult::Consume),
        }
    }
}

/// The mob and tier the clicked cage takes from this shard, `None` if it is no cage or refuses.
fn filling(host: &dyn Host, event: &UseOnEvent<'_>) -> Option<(Soul, u32)> {
    let soul = read(event.stack)?;
    let dimension = host.dimension();
    if host.level(dimension)?.block(host, event.pos)?.id(host) != cage::ID {
        return None;
    }
    let tier = rules::tier(rules::souls(damage(event.stack)));
    rules::may_fill(tier, home(host, &soul), dimension).then_some((soul, tier))
}

/// Fills the cage and uses up the shard, which a creative player keeps. False if nothing was filled.
fn fill_cage(host: &mut dyn ServerHost, event: &UseOnEvent<'_>, soul: &Soul, tier: u32) -> bool {
    if !cage::fill(host, event.pos, &soul.mob, soul.special, tier) {
        return false;
    }
    let creative = host
        .player(event.player)
        .and_then(|player| player.is_creative(&*host));
    if creative != Some(true) && set_hand(host, event, None).is_none() {
        log::error!("{ID}: the shard was not taken from the hand");
    }
    true
}

/// Puts `stack` in the hand that clicked, `None` to empty it.
fn set_hand(
    host: &mut dyn ServerHost,
    event: &UseOnEvent<'_>,
    stack: Option<ItemStack>,
) -> Option<()> {
    let slot = match event.hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    let level = host.level(host.dimension())?;
    let entity = level.entity_by_uuid(&*host, EntityUuid(event.player))?;
    let living = host.living(entity)?;
    if let Err(error) = living.set_equipment(host, slot, stack) {
        log::error!("{ID}: the hand was not changed: {error:?}");
        return None;
    }
    Some(())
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
    let mut stack = event.stack.clone();
    stack.set_damage(absorbed(damage(event.stack)).unsigned_abs());
    set_hand(host, event, Some(stack))
}

/// The damage value of a shard that took a spawner: the config says how many souls that gives.
fn absorbed(damage_now: i32) -> i32 {
    let gained = u32::try_from(settings::between_tiers()).unwrap_or(0);
    rules::add(damage_now, gained)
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

    /// The one test that changes the setting, as all of them share it.
    #[test]
    fn a_spawner_gives_the_souls_the_config_says() {
        let after = |souls| rules::souls(absorbed(rules::damage(souls)));
        settings::load("oxidized_shards", "[general]\nbetween_Tiers = 37\n");
        assert_eq!(after(10), 47);
        assert_eq!(after(1000), 1024);
        settings::load("another_mod", "[general]\nbetween_Tiers = 5\n");
        assert_eq!(after(10), 47);
        settings::load("oxidized_shards", "[general]\nbetween_Tiers = 0\n");
        assert_eq!(after(10), 10);
        settings::load("oxidized_shards", "[general]\nbetween_Tiers = many\n");
        assert_eq!(after(10), 210);
    }

    #[test]
    fn a_name_key_is_the_entity_types() {
        assert_eq!(
            name_key("minecraft:cave_spider"),
            "entity.minecraft.cave_spider"
        );
    }

    #[test]
    fn every_tooltip_line_is_opaque() {
        let pig = Soul::of_kill("minecraft:pig");
        for souls in [0, 64, 1024] {
            let (untyped, typed) = (lines(None, souls), lines(Some(&pig), souls));
            assert!(!untyped.is_empty());
            assert_eq!(typed.len(), untyped.len() + 1);
            for (_, colour) in untyped.iter().chain(&typed) {
                assert_eq!(colour >> 24, 0xFF);
            }
        }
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
