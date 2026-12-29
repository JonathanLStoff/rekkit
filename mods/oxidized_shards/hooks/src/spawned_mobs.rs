//! The mobs a soul cage spawns: which type stands for a shard's mob, the mark they carry, and no babies.

use std::cell::Cell;

use mod_api::*;
use souls::cage::Try;

use crate::told::Told;

const BLAZE: &str = "oxidized_shards:spawned_blaze";
const SKELETON: &str = "oxidized_shards:spawned_skeleton";
const WITHER_SKELETON: &str = "oxidized_shards:spawned_wither_skeleton";
const ZOMBIE: &str = "oxidized_shards:spawned_zombie";
const ZOMBIE_VILLAGER: &str = "oxidized_shards:spawned_zombie_villager";

const PIGLIN: &str = "minecraft:zombified_piglin";

const MARK: &str = "marked";

/// Whether a cage made the mob. Saved with it; what it splits into is not marked.
static CAGE_MADE: AttachmentType<bool> = AttachmentType {
    namespace: "oxidized_shards",
    name: "mobcage",
    default: || false,
    codec: Some(AttachmentCodec {
        encode: |marked| Ok(encode_mark(*marked)),
        decode: |nbt| decode_mark(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

fn encode_mark(marked: bool) -> Compound {
    let mut nbt = Compound::default();
    nbt.insert(MARK.into(), Tag::Byte(marked.into()));
    nbt
}

fn decode_mark(nbt: &Compound) -> Option<bool> {
    match nbt.get(&MARK.into()) {
        Some(Tag::Byte(marked)) => Some(*marked != 0),
        _ => None,
    }
}

/// The cage's own types, by path, and the game's type each one copies.
const TEMPLATES: [(&str, &str); 5] = [
    ("spawned_blaze", "minecraft:blaze"),
    ("spawned_skeleton", "minecraft:skeleton"),
    ("spawned_wither_skeleton", "minecraft:wither_skeleton"),
    ("spawned_zombie", "minecraft:zombie"),
    ("spawned_zombie_villager", "minecraft:zombie_villager"),
];

/// Declares the attributes of the cage's own types, all as their templates have them. A type that
/// only a content file defines has none in the live attribute map, so its equipment cannot change
/// them.
pub fn register(r: &mut dyn Registrar) {
    for (path, template) in TEMPLATES {
        if let Err(error) = r.declare_entity_attributes(path, template, vec![]) {
            log::error!("oxidized_shards:{path}: {error:?}");
        }
    }
}

/// The type a cage spawns for a shard's mob; `special` picks the wither skeleton and the zombie villager.
pub fn kind_for(mob: &str, special: bool) -> &str {
    match (mob, special) {
        ("minecraft:blaze", _) => BLAZE,
        ("minecraft:skeleton", false) => SKELETON,
        ("minecraft:skeleton", true) => WITHER_SKELETON,
        ("minecraft:zombie", false) => ZOMBIE,
        ("minecraft:zombie", true) => ZOMBIE_VILLAGER,
        _ => mob,
    }
}

/// The types a cage's limit counts together with `kind`: the original had one type for both skeletons and one for
/// both zombies.
pub fn counts_as(kind: &str) -> Vec<&str> {
    match kind {
        SKELETON | WITHER_SKELETON => vec![SKELETON, WITHER_SKELETON],
        ZOMBIE | ZOMBIE_VILLAGER => vec![ZOMBIE, ZOMBIE_VILLAGER],
        _ => vec![kind],
    }
}

thread_local! {
    /// Whether a cage's own mob is being made: its finalization runs inside [`spawn`].
    static SPAWNING: Cell<bool> = const { Cell::new(false) };
}

/// The kinds the log was told are not marked.
static UNMARKED: Told = Told::new();
/// The kinds the log was told may despawn.
static MAY_DESPAWN: Told = Told::new();

/// Spawns a marked mob, a slime or magma cube of `slime_size`; with `keep` it never despawns. None
/// if the game or a mod kept it out.
pub fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: &str,
    at: &Try,
    slime_size: Option<u32>,
    keep: bool,
) -> Option<EntityRef> {
    let pos = [at.x, at.y, at.z];
    let entity = if let Some(size) = slime_size {
        // Finalizing would draw another size, so it joins from its data, which skips that.
        let id = host.summon(level.dimension_id(), kind, pos, slime_data(size, at.yaw))?;
        host.entity(id)?
    } else {
        SPAWNING.set(true);
        let made = level.spawn_mob(host, kind, pos, SpawnReason::Spawner);
        SPAWNING.set(false);
        made?
    };
    if let Err(error) = CAGE_MADE.set(host, Holder::Entity(entity.id()), true)
        && UNMARKED.first(kind)
    {
        log::error!("a cage's {kind} was not marked: {error:?}");
    }
    if keep
        && !host
            .mob(entity)
            .is_some_and(|mob| mob.set_persistence_required(host))
        && MAY_DESPAWN.first(kind)
    {
        log::error!("a cage's {kind} may despawn");
    }
    Some(entity)
}

/// Whether a cage made this mob. Stores nothing on one it did not.
pub fn is_cage_made(host: &mut dyn ServerHost, entity: u32) -> bool {
    CAGE_MADE.has(host, Holder::Entity(entity)).unwrap_or(false)
}

/// A new slime or magma cube of this size, with the full health of its size.
fn slime_data(size: u32, yaw: f32) -> Compound {
    let mut nbt = Compound::default();
    // The game saves one less than the size.
    nbt.insert("Size".into(), Tag::Int(size as i32 - 1));
    let health = (size * size) as f32;
    nbt.insert("Health".into(), Tag::Float(health.to_bits()));
    let rotation = [yaw, 0.0].map(|angle| Tag::Float(angle.to_bits()));
    nbt.insert("Rotation".into(), Tag::List(rotation.into()));
    nbt
}

/// What a cage's zombies are finalized with: adults, on no chicken. A zombified piglin is the
/// game's own type, so it is one of a cage's only while a cage is `spawning`.
fn group_for(kind: &str, spawning: bool) -> Option<SpawnGroup> {
    let ours = matches!(kind, ZOMBIE | ZOMBIE_VILLAGER) || (spawning && kind == PIGLIN);
    ours.then_some(SpawnGroup::Zombie {
        baby: false,
        jockey: false,
        tried_camel: None,
    })
}

/// A new mob is about to be finalized.
pub fn finalize_spawn(_: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
    if let Some(group) = group_for(event.kind, SPAWNING.get()) {
        *event.group = Some(group);
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_mobs_get_the_cages_own_types() {
        assert_eq!(kind_for("minecraft:blaze", false), BLAZE);
        assert_eq!(kind_for("minecraft:blaze", true), BLAZE);
        assert_eq!(kind_for("minecraft:skeleton", false), SKELETON);
        assert_eq!(kind_for("minecraft:skeleton", true), WITHER_SKELETON);
        assert_eq!(kind_for("minecraft:zombie", false), ZOMBIE);
        assert_eq!(kind_for("minecraft:zombie", true), ZOMBIE_VILLAGER);
    }

    #[test]
    fn other_mobs_stay_themselves() {
        for mob in ["minecraft:pig", "minecraft:wither_skeleton", "other:zombie"] {
            assert_eq!(kind_for(mob, false), mob);
            assert_eq!(kind_for(mob, true), mob);
        }
    }

    #[test]
    fn both_forms_count_together() {
        for kind in [SKELETON, WITHER_SKELETON] {
            assert_eq!(counts_as(kind), [SKELETON, WITHER_SKELETON]);
        }
        for kind in [ZOMBIE, ZOMBIE_VILLAGER] {
            assert_eq!(counts_as(kind), [ZOMBIE, ZOMBIE_VILLAGER]);
        }
        for kind in [BLAZE, "minecraft:pig", "minecraft:zombie"] {
            assert_eq!(counts_as(kind), [kind]);
        }
    }

    #[test]
    fn the_mark_survives_saving() {
        let codec = CAGE_MADE.codec.as_ref().unwrap();
        for marked in [true, false] {
            let nbt = (codec.encode)(&marked).unwrap();
            assert_eq!((codec.decode)(&nbt).ok(), Some(marked));
        }
        assert!((codec.decode)(&Compound::default()).is_err());
    }

    #[test]
    fn only_the_cages_zombies_are_made_adults() {
        let adult = SpawnGroup::Zombie {
            baby: false,
            jockey: false,
            tried_camel: None,
        };
        for spawning in [true, false] {
            for kind in [ZOMBIE, ZOMBIE_VILLAGER] {
                assert_eq!(group_for(kind, spawning), Some(adult.clone()));
            }
            for kind in [BLAZE, SKELETON, WITHER_SKELETON, "minecraft:zombie"] {
                assert_eq!(group_for(kind, spawning), None);
            }
        }
        assert_eq!(group_for(PIGLIN, true), Some(adult));
        assert_eq!(group_for(PIGLIN, false), None);
    }

    #[test]
    fn a_slime_joins_with_its_size_and_health() {
        for (size, saved, health) in [(1, 0, 1.0_f32), (2, 1, 4.0), (4, 3, 16.0)] {
            let nbt = slime_data(size, 90.0);
            assert_eq!(nbt.get(&"Size".into()), Some(&Tag::Int(saved)));
            let health = Tag::Float(health.to_bits());
            assert_eq!(nbt.get(&"Health".into()), Some(&health));
        }
    }
}
