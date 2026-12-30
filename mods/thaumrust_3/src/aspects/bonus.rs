//! Aspects one stack has beside those of its kind of item.
//!
//! - [`with_contents`]: a filled jar's essentia and a potion's effects, the end
//!   of `ThaumcraftCraftingManager#getObjectTags`. Every look-up has these, an
//!   ingredient's too.
//! - [`with_bonus`]: gear and enchantments, `#getBonusTags`. Only for the stack
//!   itself: in the crucible, the research table and the hover display.
//!
//! All of it is merged: of an aspect given twice the larger amount stays.

use serde_json::Value;

use super::aspect::Aspect;
use super::list::AspectList;
use super::table::{Item, cull};
use crate::warded_jar;

/// Gear, with what its bonus depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gear {
    /// `ItemArmor`, with its armour points.
    Armor(i32),
    /// `ItemSword`, with its damage: 4 and its material's, so 6 for iron.
    Sword(i32),
    Bow,
    /// `ItemTool` (pickaxe, axe, shovel), with its harvest level: 0 for wood.
    Tool(i32),
    /// The classes `uo` (hoe) and `vi` (shears), with their durability.
    HoeOrShears(i32),
}

/// The game's and this mod's gear. None for anything else.
pub fn gear(id: &str) -> Option<Gear> {
    if let Some(own) = id.strip_prefix("thaumrust_3:") {
        return own_gear(own);
    }
    let id = id.strip_prefix("minecraft:")?;
    match id {
        "bow" => return Some(Gear::Bow),
        "shears" => return Some(Gear::HoeOrShears(238)),
        "turtle_helmet" => return Some(Gear::Armor(2)),
        _ => {}
    }
    let (material, kind) = id.split_once('_')?;
    // Helmet, chestplate, leggings, boots.
    let armor = match material {
        "leather" => Some([1, 3, 2, 1]),
        "copper" => Some([2, 4, 3, 1]),
        "golden" => Some([2, 5, 3, 1]),
        "chainmail" => Some([2, 5, 4, 1]),
        "iron" => Some([2, 6, 5, 2]),
        "diamond" | "netherite" => Some([3, 8, 6, 3]),
        _ => None,
    };
    // Sword damage, harvest level, durability.
    let tools = match material {
        "wooden" => Some((4, 0, 59)),
        "golden" => Some((4, 0, 32)),
        "stone" => Some((5, 1, 131)),
        "copper" => Some((5, 1, 190)),
        "iron" => Some((6, 2, 250)),
        "diamond" => Some((7, 3, 1561)),
        "netherite" => Some((8, 4, 2031)),
        _ => None,
    };
    match kind {
        "helmet" => armor.map(|points| Gear::Armor(points[0])),
        "chestplate" => armor.map(|points| Gear::Armor(points[1])),
        "leggings" => armor.map(|points| Gear::Armor(points[2])),
        "boots" => armor.map(|points| Gear::Armor(points[3])),
        "sword" => tools.map(|(damage, ..)| Gear::Sword(damage)),
        "pickaxe" | "axe" | "shovel" => tools.map(|(_, level, _)| Gear::Tool(level)),
        "hoe" => tools.map(|(.., durability)| Gear::HoeOrShears(durability)),
        _ => None,
    }
}

/// By the materials in `ThaumcraftApi:22-25`.
fn own_gear(id: &str) -> Option<Gear> {
    Some(match id {
        "goggles_of_revealing" | "boots_of_the_traveller" | "thaumaturges_boots" => Gear::Armor(1),
        "thaumaturges_leggings" => Gear::Armor(2),
        "thaumaturges_robe" => Gear::Armor(3),
        "thaumium_helmet" | "thaumium_boots" => Gear::Armor(2),
        "thaumium_chestplate" => Gear::Armor(6),
        "thaumium_leggings" => Gear::Armor(5),
        "thaumium_sword" => Gear::Sword(6),
        "sword_of_the_zephyr" => Gear::Sword(7),
        "thaumium_pickaxe"
        | "thaumium_axe"
        | "thaumium_shovel"
        | "pickaxe_of_the_core"
        | "axe_of_the_stream"
        | "shovel_of_the_earthmover" => Gear::Tool(3),
        "thaumium_hoe" => Gear::HoeOrShears(400),
        "hoe_of_growth" => Gear::HoeOrShears(1500),
        _ => return None,
    })
}

/// The item's aspects with its essentia or its effects, at most five. None if
/// there are none at all.
pub fn with_contents(list: Option<AspectList>, item: Item<'_>) -> Option<AspectList> {
    let mut list = list;
    if item.id == warded_jar::FILLED {
        if let Some((aspect, amount)) = essentia(item) {
            list.get_or_insert_default().merge(aspect, amount);
        }
    } else if let Some(thrown) = is_thrown(item.id) {
        add_potion(list.get_or_insert_default(), thrown, &effects(item));
    }
    list.map(cull)
}

/// The stack's aspects with those of its gear and enchantments, at most five.
/// For `gear` see [`gear`]; another mod's comes from the game's numbers.
pub fn with_bonus(list: Option<AspectList>, item: Item<'_>, gear: Option<Gear>) -> AspectList {
    let mut list = list.unwrap_or_default();
    if let Some(gear) = gear {
        add_gear(&mut list, gear);
    }
    add_enchantments(&mut list, &enchantments(item));
    cull(list)
}

fn add_gear(list: &mut AspectList, gear: Gear) {
    match gear {
        Gear::Armor(points) => list.merge(Aspect::Armor, points + 1),
        Gear::Sword(damage) => list.merge(Aspect::Weapon, damage * 2 - 4),
        Gear::Bow => list.merge(Aspect::Weapon, 6).merge(Aspect::Flight, 2),
        Gear::Tool(level) => list.merge(Aspect::Tool, (level + 1) * 2),
        // Up to the uses of wood, stone and iron. Gold has fewer than wood, so
        // the original's own test for it never decides anything.
        Gear::HoeOrShears(durability) => list.merge(
            Aspect::Tool,
            match durability {
                ..=59 => 1,
                60..=131 => 2,
                132..=250 => 4,
                _ => 8,
            },
        ),
    };
}

/// What an enchantment gives and how much for each level. Nothing for one the
/// original does not know; its levels still count for Magic.
fn of_enchantment(id: &str) -> (&'static [Aspect], i32) {
    use Aspect::*;
    match id {
        "minecraft:respiration" => (&[Wind], 2),
        "minecraft:aqua_affinity" => (&[Water], 2),
        "minecraft:bane_of_arthropods" => (&[Insect], 2),
        "minecraft:efficiency" => (&[Tool], 2),
        "minecraft:feather_falling" => (&[Flight], 2),
        "minecraft:fire_aspect" | "minecraft:flame" => (&[Fire], 2),
        "minecraft:fortune" | "minecraft:looting" => (&[Valuable], 2),
        "minecraft:infinity" => (&[Craft], 2),
        "minecraft:knockback" | "minecraft:punch" => (&[Wind], 2),
        "minecraft:power" | "minecraft:sharpness" => (&[Weapon], 2),
        "minecraft:protection" => (&[Armor], 2),
        "minecraft:silk_touch" => (&[Exchange], 2),
        "minecraft:smite" => (&[Destruction], 2),
        "minecraft:unbreaking" => (&[Rock], 2),
        "minecraft:blast_protection" => (&[Armor, Destruction], 1),
        "minecraft:fire_protection" => (&[Armor, Fire], 1),
        "minecraft:projectile_protection" => (&[Armor, Flight], 1),
        "minecraft:thorns" => (&[Weapon, Plant], 1),
        "thaumrust_3:charging" => (&[Exchange], 2),
        "thaumrust_3:frugal" => (&[Control], 2),
        "thaumrust_3:haste" => (&[Motion], 2),
        "thaumrust_3:potency" => (&[Power], 2),
        "thaumrust_3:wandfortune" => (&[Valuable], 2),
        "thaumrust_3:repair" => (&[Craft, Tool], 1),
        _ => (&[], 0),
    }
}

fn add_enchantments(list: &mut AspectList, enchantments: &[(&str, i32)]) {
    let mut levels = 0;
    for &(id, level) in enchantments {
        let (aspects, each) = of_enchantment(id);
        for &aspect in aspects {
            list.merge(aspect, level * each);
        }
        levels += level;
    }
    if levels > 0 {
        list.merge(Aspect::Magic, levels * 2);
    }
}

/// The stack's enchantments with their levels; a book's stored ones if it has
/// none itself.
fn enchantments(item: Item<'_>) -> Vec<(&str, i32)> {
    let read = |component: &str| -> Vec<(&str, i32)> {
        let Some(value) = item.components.get(component) else {
            return Vec::new();
        };
        // Older versions of the game have them one step deeper.
        let levels = value.get("levels").unwrap_or(value).as_object();
        let levels = levels.into_iter().flatten();
        levels
            .filter_map(|(id, level)| Some((id.as_str(), number(level)?.clamp(0, 255))))
            .collect()
    };
    let own = read("minecraft:enchantments");
    if own.is_empty() && item.id == "minecraft:enchanted_book" {
        return read("minecraft:stored_enchantments");
    }
    own
}

/// What a filled jar holds.
fn essentia(item: Item<'_>) -> Option<(Aspect, i32)> {
    let data = item.components.get("minecraft:custom_data")?;
    let aspect = Aspect::from_key(data.get(warded_jar::ASPECT)?.as_str()?)?;
    let amount = number(data.get(warded_jar::AMOUNT)?)?;
    warded_jar::Jar::holding(aspect, amount).contents()
}

/// Whether a potion is one to throw; None for what is no potion.
fn is_thrown(id: &str) -> Option<bool> {
    match id {
        "minecraft:potion" => Some(false),
        "minecraft:splash_potion" | "minecraft:lingering_potion" => Some(true),
        _ => None,
    }
}

/// The effects of a kind of potion with their levels, from 1.
fn effects_of_kind(potion: &str) -> Vec<(&'static str, i32)> {
    let potion = potion.strip_prefix("minecraft:").unwrap_or(potion);
    let (kind, strong) = match potion.strip_prefix("strong_") {
        Some(kind) => (kind, true),
        None => (potion.strip_prefix("long_").unwrap_or(potion), false),
    };
    let level = if strong { 2 } else { 1 };
    let effect = match kind {
        "turtle_master" if strong => return vec![("slowness", 6), ("resistance", 4)],
        "turtle_master" => return vec![("slowness", 4), ("resistance", 3)],
        "slowness" if strong => return vec![("slowness", 4)],
        "swiftness" => "speed",
        "leaping" => "jump_boost",
        "healing" => "instant_health",
        "harming" => "instant_damage",
        "slowness" => "slowness",
        "strength" => "strength",
        "poison" => "poison",
        "regeneration" => "regeneration",
        "fire_resistance" => "fire_resistance",
        "water_breathing" => "water_breathing",
        "invisibility" => "invisibility",
        "night_vision" => "night_vision",
        "weakness" => "weakness",
        "slow_falling" => "slow_falling",
        "luck" => "luck",
        "wind_charged" => "wind_charged",
        "weaving" => "weaving",
        "oozing" => "oozing",
        "infested" => "infested",
        // Water, awkward, mundane and thick have none.
        _ => return Vec::new(),
    };
    vec![(effect, level)]
}

/// A potion's effects with their levels: those of its kind and its own.
fn effects(item: Item<'_>) -> Vec<(&str, i32)> {
    let Some(contents) = item.components.get("minecraft:potion_contents") else {
        return Vec::new();
    };
    let kind = contents
        .as_str()
        .or_else(|| contents.get("potion")?.as_str());
    let mut effects: Vec<(&str, i32)> = kind.map(effects_of_kind).unwrap_or_default();
    let custom = contents.get("custom_effects").and_then(Value::as_array);
    for effect in custom.into_iter().flatten() {
        let Some(id) = effect.get("id").and_then(Value::as_str) else {
            continue;
        };
        let amplifier = effect.get("amplifier").and_then(number).unwrap_or(0);
        let id = id.strip_prefix("minecraft:").unwrap_or(id);
        effects.push((id, amplifier.clamp(0, 255) + 1));
    }
    effects
}

fn add_potion(list: &mut AspectList, thrown: bool, effects: &[(&str, i32)]) {
    list.merge(Aspect::Water, 1);
    if thrown && !effects.is_empty() {
        list.merge(Aspect::Destruction, 2);
    }
    for &(effect, level) in effects {
        list.merge(Aspect::Magic, level * 2);
        let aspect = match effect {
            "fire_resistance" => {
                list.merge(Aspect::Armor, level);
                list.merge(Aspect::Fire, level * 2);
                continue;
            }
            "speed" => Aspect::Motion,
            "slowness" | "mining_fatigue" => Aspect::Trap,
            "haste" => Aspect::Tool,
            "strength" => Aspect::Weapon,
            "instant_health" | "regeneration" => Aspect::Heal,
            "instant_damage" | "hunger" | "weakness" => Aspect::Death,
            "jump_boost" => Aspect::Flight,
            "nausea" => Aspect::Eldritch,
            "resistance" => Aspect::Armor,
            "water_breathing" => Aspect::Wind,
            "invisibility" | "night_vision" => Aspect::Vision,
            "blindness" => Aspect::Dark,
            "poison" => Aspect::Poison,
            // Newer than the original: Magic only.
            _ => continue,
        };
        list.merge(aspect, level * 3);
    }
}

/// A whole number, also one kept as text, as custom data can be.
fn number(value: &Value) -> Option<i32> {
    match value {
        Value::String(text) => text.parse().ok(),
        _ => i32::try_from(value.as_i64()?).ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Aspect::*;
    use serde_json::json;

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    fn contents(id: &str, components: Value) -> Option<AspectList> {
        let components = &components;
        with_contents(None, Item { id, components })
    }

    /// The bonus of an item without aspects of its own.
    fn bonus(id: &str, components: Value) -> AspectList {
        let components = &components;
        with_bonus(None, Item { id, components }, gear(id))
    }

    fn enchanted(id: &str, level: i32) -> AspectList {
        bonus("a:b", json!({ "minecraft:enchantments": { id: level } }))
    }

    fn brewed(id: &str, potion: &str) -> AspectList {
        let components = json!({ "minecraft:potion_contents": { "potion": potion } });
        contents(id, components).unwrap()
    }

    #[test]
    fn every_effect() {
        for (effect, aspect) in [
            ("speed", Motion),
            ("slowness", Trap),
            ("haste", Tool),
            ("mining_fatigue", Trap),
            ("strength", Weapon),
            ("instant_health", Heal),
            ("instant_damage", Death),
            ("jump_boost", Flight),
            ("nausea", Eldritch),
            ("regeneration", Heal),
            ("resistance", Armor),
            ("water_breathing", Wind),
            ("invisibility", Vision),
            ("blindness", Dark),
            ("night_vision", Vision),
            ("hunger", Death),
            ("weakness", Death),
            ("poison", Poison),
        ] {
            for level in 1..=3 {
                let own = json!([{ "id": format!("minecraft:{effect}"), "amplifier": level - 1 }]);
                let components = json!({ "minecraft:potion_contents": { "custom_effects": own } });
                assert_eq!(
                    contents("minecraft:potion", components).unwrap(),
                    list(&[(Water, 1), (Magic, 2 * level), (aspect, 3 * level)]),
                    "{effect} {level}"
                );
            }
        }
    }

    #[test]
    fn fire_resistance_is_armor_and_fire() {
        let own = json!([{ "id": "minecraft:fire_resistance", "amplifier": 1 }]);
        let components = json!({ "minecraft:potion_contents": { "custom_effects": own } });
        assert_eq!(
            contents("minecraft:potion", components).unwrap(),
            list(&[(Water, 1), (Magic, 4), (Armor, 2), (Fire, 4)])
        );
    }

    #[test]
    fn every_kind_of_potion() {
        for (potion, expected) in [
            ("swiftness", vec![(Magic, 2), (Motion, 3)]),
            ("long_swiftness", vec![(Magic, 2), (Motion, 3)]),
            ("strong_swiftness", vec![(Magic, 4), (Motion, 6)]),
            ("slowness", vec![(Magic, 2), (Trap, 3)]),
            ("strong_slowness", vec![(Magic, 8), (Trap, 12)]),
            ("strong_leaping", vec![(Magic, 4), (Flight, 6)]),
            ("strength", vec![(Magic, 2), (Weapon, 3)]),
            ("healing", vec![(Magic, 2), (Heal, 3)]),
            ("strong_harming", vec![(Magic, 4), (Death, 6)]),
            ("long_poison", vec![(Magic, 2), (Poison, 3)]),
            ("regeneration", vec![(Magic, 2), (Heal, 3)]),
            ("fire_resistance", vec![(Magic, 2), (Armor, 1), (Fire, 2)]),
            ("water_breathing", vec![(Magic, 2), (Wind, 3)]),
            ("invisibility", vec![(Magic, 2), (Vision, 3)]),
            ("night_vision", vec![(Magic, 2), (Vision, 3)]),
            ("weakness", vec![(Magic, 2), (Death, 3)]),
            ("turtle_master", vec![(Magic, 8), (Trap, 12), (Armor, 9)]),
            (
                "strong_turtle_master",
                vec![(Magic, 12), (Trap, 18), (Armor, 12)],
            ),
            ("slow_falling", vec![(Magic, 2)]),
            ("luck", vec![(Magic, 2)]),
            ("wind_charged", vec![(Magic, 2)]),
            ("weaving", vec![(Magic, 2)]),
            ("oozing", vec![(Magic, 2)]),
            ("infested", vec![(Magic, 2)]),
            ("awkward", vec![]),
            ("water", vec![]),
        ] {
            let mut expected = list(&expected);
            expected.merge(Water, 1);
            let id = format!("minecraft:{potion}");
            assert_eq!(brewed("minecraft:potion", &id), expected, "{potion}");
        }
    }

    #[test]
    fn thrown_potions_add_destruction_if_they_do_anything() {
        for id in ["minecraft:splash_potion", "minecraft:lingering_potion"] {
            assert_eq!(
                brewed(id, "minecraft:strong_harming"),
                list(&[(Water, 1), (Destruction, 2), (Magic, 4), (Death, 6)])
            );
            assert_eq!(brewed(id, "minecraft:water"), list(&[(Water, 1)]));
        }
        let short = json!({ "minecraft:potion_contents": "minecraft:swiftness" });
        assert_eq!(contents("minecraft:tipped_arrow", short.clone()), None);
        assert_eq!(contents("minecraft:potion", short).unwrap().len(), 3);
        assert_eq!(
            contents("minecraft:potion", Value::Null),
            Some(list(&[(Water, 1)]))
        );
    }

    #[test]
    fn several_effects_merge_and_five_aspects_stay() {
        let own = json!([
            { "id": "minecraft:hunger" },
            { "id": "minecraft:weakness", "amplifier": 1 },
            { "id": "minecraft:speed", "amplifier": 2 },
            { "id": "minecraft:poison", "amplifier": 1 },
        ]);
        let components = json!({ "minecraft:potion_contents": { "custom_effects": own } });
        // Water 1 is the smallest of six.
        assert_eq!(
            contents("minecraft:splash_potion", components).unwrap(),
            list(&[
                (Destruction, 2),
                (Magic, 6),
                (Death, 6),
                (Motion, 9),
                (Poison, 6)
            ])
        );
    }

    #[test]
    fn filled_jar() {
        let jar = |amount: Value| json!({ "minecraft:custom_data": { "aspect": "fire", "amount": amount } });
        let id = warded_jar::FILLED;
        for amount in [json!(40), json!("40")] {
            assert_eq!(contents(id, jar(amount)), Some(list(&[(Fire, 40)])));
        }
        let components = &jar(json!(3));
        let own = list(&[(Fire, 5), (Crystal, 2)]);
        let item = Item { id, components };
        assert_eq!(with_contents(Some(own.clone()), item), Some(own));
        assert_eq!(contents(id, Value::Null), None);
        assert_eq!(contents(warded_jar::BLOCK, jar(json!(40))), None);
    }

    #[test]
    fn armor_is_its_points_and_one() {
        for (material, points) in [
            ("leather", [1, 3, 2, 1]),
            ("copper", [2, 4, 3, 1]),
            ("golden", [2, 5, 3, 1]),
            ("chainmail", [2, 5, 4, 1]),
            ("iron", [2, 6, 5, 2]),
            ("diamond", [3, 8, 6, 3]),
            ("netherite", [3, 8, 6, 3]),
        ] {
            let pieces = ["helmet", "chestplate", "leggings", "boots"];
            for (piece, points) in pieces.into_iter().zip(points) {
                let id = format!("minecraft:{material}_{piece}");
                let expected = list(&[(Armor, points + 1)]);
                assert_eq!(bonus(&id, Value::Null), expected, "{id}");
            }
        }
        assert_eq!(
            bonus("minecraft:turtle_helmet", Value::Null),
            list(&[(Armor, 3)])
        );
    }

    #[test]
    fn swords_tools_and_hoes() {
        for (material, sword, tool, hoe) in [
            ("wooden", 4, 2, 1),
            ("golden", 4, 2, 1),
            ("stone", 6, 4, 2),
            ("copper", 6, 4, 4),
            ("iron", 8, 6, 4),
            ("diamond", 10, 8, 8),
            ("netherite", 12, 10, 8),
        ] {
            let of = |kind: &str| bonus(&format!("minecraft:{material}_{kind}"), Value::Null);
            assert_eq!(of("sword"), list(&[(Weapon, sword)]), "{material}");
            for kind in ["pickaxe", "axe", "shovel"] {
                assert_eq!(of(kind), list(&[(Tool, tool)]), "{material} {kind}");
            }
            assert_eq!(of("hoe"), list(&[(Tool, hoe)]), "{material}");
        }
    }

    #[test]
    fn hoes_and_shears_go_by_durability() {
        for (durability, tool) in [
            (32, 1),
            (59, 1),
            (60, 2),
            (131, 2),
            (132, 4),
            (238, 4),
            (250, 4),
            (251, 8),
        ] {
            let gear = Some(Gear::HoeOrShears(durability));
            assert_eq!(
                with_bonus(None, Item::plain("a:b"), gear),
                list(&[(Tool, tool)]),
                "{durability}"
            );
        }
        assert_eq!(bonus("minecraft:shears", Value::Null), list(&[(Tool, 4)]));
    }

    #[test]
    fn bow_and_what_is_no_gear() {
        assert_eq!(
            bonus("minecraft:bow", Value::Null),
            list(&[(Weapon, 6), (Flight, 2)])
        );
        for id in [
            "minecraft:crossbow",
            "minecraft:iron_ingot",
            "minecraft:diamond",
            "minecraft:iron_horse_armor",
            "a:iron_sword",
            "thaumrust_3:thaumium_ingot",
        ] {
            assert_eq!(gear(id), None, "{id}");
        }
    }

    #[test]
    fn own_gear_by_its_materials() {
        for (id, aspect, amount) in [
            ("goggles_of_revealing", Armor, 2),
            ("boots_of_the_traveller", Armor, 2),
            ("thaumaturges_robe", Armor, 4),
            ("thaumaturges_leggings", Armor, 3),
            ("thaumaturges_boots", Armor, 2),
            ("thaumium_helmet", Armor, 3),
            ("thaumium_chestplate", Armor, 7),
            ("thaumium_leggings", Armor, 6),
            ("thaumium_boots", Armor, 3),
            ("thaumium_sword", Weapon, 8),
            ("sword_of_the_zephyr", Weapon, 10),
            ("thaumium_pickaxe", Tool, 8),
            ("thaumium_axe", Tool, 8),
            ("thaumium_shovel", Tool, 8),
            ("pickaxe_of_the_core", Tool, 8),
            ("axe_of_the_stream", Tool, 8),
            ("shovel_of_the_earthmover", Tool, 8),
            ("thaumium_hoe", Tool, 8),
            ("hoe_of_growth", Tool, 8),
        ] {
            let id = format!("thaumrust_3:{id}");
            assert_eq!(bonus(&id, Value::Null), list(&[(aspect, amount)]), "{id}");
        }
    }

    #[test]
    fn enchantments_at_two_a_level() {
        for (id, aspect) in [
            ("minecraft:respiration", Wind),
            ("minecraft:aqua_affinity", Water),
            ("minecraft:bane_of_arthropods", Insect),
            ("minecraft:efficiency", Tool),
            ("minecraft:feather_falling", Flight),
            ("minecraft:fire_aspect", Fire),
            ("minecraft:flame", Fire),
            ("minecraft:fortune", Valuable),
            ("minecraft:infinity", Craft),
            ("minecraft:knockback", Wind),
            ("minecraft:looting", Valuable),
            ("minecraft:power", Weapon),
            ("minecraft:protection", Armor),
            ("minecraft:punch", Wind),
            ("minecraft:sharpness", Weapon),
            ("minecraft:silk_touch", Exchange),
            ("minecraft:smite", Destruction),
            ("minecraft:unbreaking", Rock),
            ("thaumrust_3:charging", Exchange),
            ("thaumrust_3:frugal", Control),
            ("thaumrust_3:haste", Motion),
            ("thaumrust_3:potency", Power),
            ("thaumrust_3:wandfortune", Valuable),
        ] {
            for level in [1, 3] {
                let expected = list(&[(aspect, 2 * level), (Magic, 2 * level)]);
                assert_eq!(enchanted(id, level), expected, "{id} {level}");
            }
        }
    }

    #[test]
    fn enchantments_at_one_a_level_each() {
        for (id, first, second) in [
            ("minecraft:blast_protection", Armor, Destruction),
            ("minecraft:fire_protection", Armor, Fire),
            ("minecraft:projectile_protection", Armor, Flight),
            ("minecraft:thorns", Weapon, Plant),
            ("thaumrust_3:repair", Craft, Tool),
        ] {
            for level in [1, 3] {
                let expected = list(&[(first, level), (second, level), (Magic, 2 * level)]);
                assert_eq!(enchanted(id, level), expected, "{id} {level}");
            }
        }
    }

    #[test]
    fn newer_enchantments_are_magic_alone() {
        for id in ["minecraft:mending", "minecraft:sweeping_edge", "a:b"] {
            assert_eq!(enchanted(id, 2), list(&[(Magic, 4)]), "{id}");
        }
        assert!(bonus("a:b", json!({ "minecraft:enchantments": {} })).is_empty());
    }

    #[test]
    fn enchanted_iron_sword_keeps_the_larger_amounts() {
        let levels = json!({ "minecraft:sharpness": 5, "minecraft:knockback": 2 });
        let own = list(&[(Metal, 13), (Wood, 1)]);
        let expected = list(&[(Metal, 13), (Wood, 1), (Weapon, 10), (Magic, 14), (Wind, 4)]);
        for value in [levels.clone(), json!({ "levels": levels })] {
            let components = &json!({ "minecraft:enchantments": value });
            let id = "minecraft:iron_sword";
            let item = Item { id, components };
            assert_eq!(with_bonus(Some(own.clone()), item, gear(id)), expected);
        }
    }

    #[test]
    fn five_aspects_stay_the_smallest_goes() {
        let components = &json!({ "minecraft:enchantments": {
            "minecraft:sharpness": 5, "minecraft:knockback": 2, "minecraft:looting": 3 } });
        let id = "minecraft:iron_sword";
        let own = Some(list(&[(Metal, 13), (Wood, 1)]));
        assert_eq!(
            with_bonus(own, Item { id, components }, gear(id)),
            list(&[
                (Metal, 13),
                (Weapon, 10),
                (Magic, 20),
                (Wind, 4),
                (Valuable, 6)
            ])
        );
    }

    #[test]
    fn only_books_count_stored_enchantments() {
        let stored = json!({ "minecraft:stored_enchantments": { "minecraft:smite": 4 } });
        assert_eq!(
            bonus("minecraft:enchanted_book", stored.clone()),
            list(&[(Destruction, 8), (Magic, 8)])
        );
        assert!(bonus("minecraft:book", stored).is_empty());
        let both = json!({
            "minecraft:enchantments": { "minecraft:unbreaking": 1 },
            "minecraft:stored_enchantments": { "minecraft:smite": 4 },
        });
        assert_eq!(
            bonus("minecraft:enchanted_book", both),
            list(&[(Rock, 2), (Magic, 2)])
        );
    }
}
