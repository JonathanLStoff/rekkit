//! `additional/disableMobNames`: entities the server never lets in.
//!
//! An entry is a name of today (`minecraft:zombie`, `zombie`, `openblocks:luggage`), or a mob's name
//! or class in the original's game (`PigZombie`, `net.minecraft.entity.monster.EntityPigZombie`), so
//! that a list copied from an old server still works.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;

/// The mobs of the original's game: name, class below `net.minecraft.entity`, and what they are
/// today. Kinds that were one class then (a wither skeleton was a skeleton) are all named.
const OLD_NAMES: &[(&str, &str, &[&str])] = &[
    ("Bat", "passive.EntityBat", &["bat"]),
    ("Blaze", "monster.EntityBlaze", &["blaze"]),
    ("CaveSpider", "monster.EntityCaveSpider", &["cave_spider"]),
    ("Chicken", "passive.EntityChicken", &["chicken"]),
    ("Cow", "passive.EntityCow", &["cow"]),
    ("Creeper", "monster.EntityCreeper", &["creeper"]),
    ("EnderDragon", "boss.EntityDragon", &["ender_dragon"]),
    ("Enderman", "monster.EntityEnderman", &["enderman"]),
    (
        "EntityHorse",
        "passive.EntityHorse",
        &["horse", "donkey", "mule", "zombie_horse", "skeleton_horse"],
    ),
    ("Ghast", "monster.EntityGhast", &["ghast"]),
    ("Giant", "monster.EntityGiantZombie", &["giant"]),
    ("LavaSlime", "monster.EntityMagmaCube", &["magma_cube"]),
    ("MushroomCow", "passive.EntityMooshroom", &["mooshroom"]),
    ("Ozelot", "passive.EntityOcelot", &["ocelot", "cat"]),
    ("Pig", "passive.EntityPig", &["pig"]),
    (
        "PigZombie",
        "monster.EntityPigZombie",
        &["zombified_piglin"],
    ),
    ("Sheep", "passive.EntitySheep", &["sheep"]),
    ("Silverfish", "monster.EntitySilverfish", &["silverfish"]),
    (
        "Skeleton",
        "monster.EntitySkeleton",
        &["skeleton", "wither_skeleton"],
    ),
    ("Slime", "monster.EntitySlime", &["slime"]),
    ("SnowMan", "monster.EntitySnowman", &["snow_golem"]),
    ("Spider", "monster.EntitySpider", &["spider"]),
    ("Squid", "passive.EntitySquid", &["squid"]),
    ("Villager", "passive.EntityVillager", &["villager"]),
    ("VillagerGolem", "monster.EntityIronGolem", &["iron_golem"]),
    ("Witch", "monster.EntityWitch", &["witch"]),
    ("WitherBoss", "boss.EntityWither", &["wither"]),
    ("Wolf", "passive.EntityWolf", &["wolf"]),
    (
        "Zombie",
        "monster.EntityZombie",
        &["zombie", "zombie_villager"],
    ),
];

/// The kinds made from the setting, kept while the setting stays the same.
static IN_FORCE: Mutex<Option<Blacklist>> = Mutex::new(None);

#[derive(Debug, Default, PartialEq)]
struct Blacklist {
    /// The setting this was made from.
    names: Vec<String>,
    kinds: HashSet<String>,
    unknown: BTreeSet<String>,
}

impl Blacklist {
    /// `exists` tells whether the game has an entity type of that id.
    fn new(names: &[String], exists: impl Fn(&str) -> bool) -> Self {
        let mut list = Self {
            names: names.to_vec(),
            ..Self::default()
        };
        for name in names {
            let kinds = kinds(name, &exists);
            if kinds.is_empty() {
                list.unknown.insert(name.clone());
            }
            list.kinds.extend(kinds);
        }
        list
    }
}

fn kinds(name: &str, exists: impl Fn(&str) -> bool) -> Vec<String> {
    let class = name.strip_prefix("net.minecraft.entity.");
    let old = OLD_NAMES
        .iter()
        .find(|(old, path, _)| *old == name || class == Some(path));
    let ids = match old {
        Some((.., today)) => today.iter().map(|id| format!("minecraft:{id}")).collect(),
        None if name.contains(':') => vec![name.to_owned()],
        None => vec![format!("minecraft:{name}")],
    };
    // The original's list of names has no player, who could not be kept out by it.
    ids.into_iter()
        .filter(|id| id != "minecraft:player" && exists(id))
        .collect()
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Keeps a listed entity out: the engine takes it out of the world again, also one that comes back
/// with its chunk.
pub fn entity_join_level(host: &dyn ServerHost, event: &EntityJoinLevelEvent<'_>) -> Flow {
    let mut in_force = IN_FORCE.lock().unwrap_or_else(PoisonError::into_inner);
    if is_kept_out(
        &mut in_force,
        &settings().additional.disable_mob_names,
        event.kind,
        |id| host.entity_type_exists(id),
    ) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn is_kept_out(
    in_force: &mut Option<Blacklist>,
    names: &[String],
    kind: &str,
    exists: impl Fn(&str) -> bool,
) -> bool {
    if names.is_empty() {
        return false;
    }
    if in_force.as_ref().is_none_or(|list| list.names != names) {
        let list = Blacklist::new(names, exists);
        if !list.unknown.is_empty() {
            log::warn!("Can't identify mobs for blacklist: {:?}", list.unknown);
        }
        *in_force = Some(list);
    }
    in_force
        .as_ref()
        .is_some_and(|list| list.kinds.contains(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn exists(id: &str) -> bool {
        [
            "minecraft:zombie",
            "minecraft:zombie_villager",
            "minecraft:zombified_piglin",
            "minecraft:cow",
            "minecraft:player",
            "openblocks:luggage",
        ]
        .contains(&id)
    }

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    fn kept_out(listed: &[&str], kind: &str) -> bool {
        is_kept_out(&mut None, &names(listed), kind, exists)
    }

    #[test]
    fn an_empty_list_keeps_nothing_out() {
        assert!(!kept_out(&[], "minecraft:zombie"));
    }

    #[test]
    fn a_name_of_today_matches_its_kind_only() {
        for name in ["zombie", "minecraft:zombie"] {
            assert!(kept_out(&[name], "minecraft:zombie"));
            assert!(!kept_out(&[name], "minecraft:zombie_villager"));
            assert!(!kept_out(&[name], "minecraft:cow"));
        }
        assert!(kept_out(
            &["cow", "openblocks:luggage"],
            "openblocks:luggage"
        ));
    }

    #[test]
    fn an_old_name_and_an_old_class_match() {
        for name in ["PigZombie", "net.minecraft.entity.monster.EntityPigZombie"] {
            assert!(kept_out(&[name], "minecraft:zombified_piglin"));
            assert!(!kept_out(&[name], "minecraft:zombie"));
        }
        assert!(kept_out(&["Zombie"], "minecraft:zombie_villager"));
    }

    #[test]
    fn an_unknown_name_is_noted_and_the_others_count() {
        let list = Blacklist::new(&names(&["Nobody", "cow", "minecraft:player"]), exists);
        assert_eq!(
            list.unknown,
            BTreeSet::from(["Nobody".to_owned(), "minecraft:player".to_owned()])
        );
        assert_eq!(list.kinds, HashSet::from(["minecraft:cow".to_owned()]));
    }

    #[test]
    fn the_list_is_made_once_and_again_when_the_setting_changes() {
        let asked = Cell::new(0);
        let counting = |id: &str| {
            asked.set(asked.get() + 1);
            exists(id)
        };
        let mut in_force = None;
        let cow = names(&["cow"]);
        for _ in 0..3 {
            assert!(is_kept_out(&mut in_force, &cow, "minecraft:cow", counting));
        }
        assert_eq!(asked.get(), 1);
        let zombie = names(&["zombie"]);
        assert!(!is_kept_out(
            &mut in_force,
            &zombie,
            "minecraft:cow",
            counting
        ));
        assert!(is_kept_out(
            &mut in_force,
            &zombie,
            "minecraft:zombie",
            counting
        ));
        assert_eq!(asked.get(), 2);
    }
}
