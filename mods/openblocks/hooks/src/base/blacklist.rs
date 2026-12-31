//! `additional/disableMobNames`: entities the server never lets in.
//!
//! An entry is a name of today (`minecraft:zombie`, `zombie`, `openblocks:luggage_mob`), or an
//! entity's name or class in the original's game (`PigZombie`, `OpenBlocks.Luggage`,
//! `net.minecraft.entity.monster.EntityPigZombie`), so that a list copied from an old server still
//! works.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;

/// The entities of the original's game (`EntityList`): name, class below `net.minecraft.entity`, and
/// what they are today. Kinds that were one class then (a wither skeleton was a skeleton) are all
/// named.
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
    // What is no mob.
    ("Arrow", "projectile.EntityArrow", &["arrow"]),
    ("Boat", "item.EntityBoat", BOATS),
    ("EnderCrystal", "item.EntityEnderCrystal", &["end_crystal"]),
    ("EyeOfEnderSignal", "item.EntityEnderEye", &["eye_of_ender"]),
    ("FallingSand", "item.EntityFallingBlock", &["falling_block"]),
    ("Fireball", "projectile.EntityLargeFireball", &["fireball"]),
    (
        "FireworksRocketEntity",
        "item.EntityFireworkRocket",
        &["firework_rocket"],
    ),
    ("Item", "item.EntityItem", &["item"]),
    ("ItemFrame", "item.EntityItemFrame", &["item_frame"]),
    ("LeashKnot", "EntityLeashKnot", &["leash_knot"]),
    (
        "MinecartChest",
        "item.EntityMinecartChest",
        &["chest_minecart"],
    ),
    (
        "MinecartCommandBlock",
        "EntityMinecartCommandBlock",
        &["command_block_minecart"],
    ),
    (
        "MinecartFurnace",
        "item.EntityMinecartFurnace",
        &["furnace_minecart"],
    ),
    (
        "MinecartHopper",
        "item.EntityMinecartHopper",
        &["hopper_minecart"],
    ),
    (
        "MinecartRideable",
        "item.EntityMinecartEmpty",
        &["minecart"],
    ),
    (
        "MinecartSpawner",
        "ai.EntityMinecartMobSpawner",
        &["spawner_minecart"],
    ),
    ("MinecartTNT", "item.EntityMinecartTNT", &["tnt_minecart"]),
    ("Painting", "item.EntityPainting", &["painting"]),
    ("PrimedTnt", "item.EntityTNTPrimed", &["tnt"]),
    (
        "SmallFireball",
        "projectile.EntitySmallFireball",
        &["small_fireball"],
    ),
    ("Snowball", "projectile.EntitySnowball", &["snowball"]),
    (
        "ThrownEnderpearl",
        "item.EntityEnderPearl",
        &["ender_pearl"],
    ),
    (
        "ThrownExpBottle",
        "item.EntityExpBottle",
        &["experience_bottle"],
    ),
    (
        "ThrownPotion",
        "projectile.EntityPotion",
        &["splash_potion", "lingering_potion"],
    ),
    (
        "WitherSkull",
        "projectile.EntityWitherSkull",
        &["wither_skull"],
    ),
    ("XPOrb", "item.EntityXPOrb", &["experience_orb"]),
];

/// One entity then, whatever its wood.
const BOATS: &[&str] = &[
    "oak_boat",
    "spruce_boat",
    "birch_boat",
    "jungle_boat",
    "acacia_boat",
    "dark_oak_boat",
    "mangrove_boat",
    "cherry_boat",
    "pale_oak_boat",
    "bamboo_raft",
];

/// The original's own (`OpenBlocks#preInit`): name below `OpenBlocks.`, class below
/// `openblocks.common.entity`, and what it is here. The magnet without a player hung on another
/// mod's turtles and does not exist here.
const OWN_NAMES: &[(&str, &str, &[&str])] = &[
    ("Cartographer", "EntityCartographer", &["cartographer"]),
    (
        "EntityItemProjectile",
        "EntityItemProjectile",
        &["entity_item_projectile"],
    ),
    ("GoldenEye", "EntityGoldenEye", &["golden_eye"]),
    ("Hang Glider", "EntityHangGlider", &["hang_glider"]),
    ("Luggage", "EntityLuggage", &["luggage_mob"]),
    ("Magnet", "EntityMagnet", &[]),
    ("MiniMe", "EntityMiniMe", &["mini_me"]),
    ("MountedBlock", "EntityMountedBlock", &["mounted_block"]),
    (
        "Player-Magnet",
        "EntityMagnet$PlayerBound",
        &["player_magnet"],
    ),
    ("XPOrbNoFly", "EntityXPOrbNoFly", &["xp_orb_no_fly"]),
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
            match kinds(name, &exists) {
                Some(kinds) => list.kinds.extend(kinds),
                None => {
                    list.unknown.insert(name.clone());
                }
            }
        }
        list
    }
}

/// The ids of what had this name or class in the original's game.
fn old(name: &str) -> Option<Vec<String>> {
    let find = |names: &[(&str, &str, &[&str])], space: &str, name: Option<&str>, class| {
        let mut names = names.iter();
        let (.., today) =
            names.find(|(old, path, _)| name == Some(*old) || class == Some(*path))?;
        Some(today.iter().map(|id| format!("{space}:{id}")).collect())
    };
    let class = name.strip_prefix("net.minecraft.entity.");
    find(OLD_NAMES, "minecraft", Some(name), class).or_else(|| {
        let class = name.strip_prefix("openblocks.common.entity.");
        find(
            OWN_NAMES,
            "openblocks",
            name.strip_prefix("OpenBlocks."),
            class,
        )
    })
}

/// None for a name nobody knows.
fn kinds(name: &str, exists: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    if let Some(ids) = old(name) {
        return Some(ids.into_iter().filter(|id| exists(id)).collect());
    }
    let id = if name.contains(':') {
        name.to_owned()
    } else {
        format!("minecraft:{name}")
    };
    // The original's list of names has no player, who could not be kept out by it.
    (id != "minecraft:player" && exists(&id)).then(|| vec![id])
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
            "minecraft:tnt",
            "openblocks:luggage_mob",
            "openblocks:player_magnet",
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
            &["cow", "openblocks:luggage_mob"],
            "openblocks:luggage_mob"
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
    fn the_mods_own_and_what_is_no_mob_match_too() {
        for name in [
            "OpenBlocks.Luggage",
            "openblocks.common.entity.EntityLuggage",
        ] {
            assert!(kept_out(&[name], "openblocks:luggage_mob"));
            assert!(!kept_out(&[name], "openblocks:player_magnet"));
        }
        let bound = "openblocks.common.entity.EntityMagnet$PlayerBound";
        assert!(kept_out(&[bound], "openblocks:player_magnet"));
        assert!(kept_out(&["PrimedTnt"], "minecraft:tnt"));
        // Known, though there is none here.
        let list = Blacklist::new(&names(&["OpenBlocks.Magnet", "Luggage"]), exists);
        assert_eq!(list.unknown, BTreeSet::from(["Luggage".to_owned()]));
        assert!(list.kinds.is_empty());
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
