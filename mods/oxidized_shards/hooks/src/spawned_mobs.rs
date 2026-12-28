//! The mobs a soul cage spawns: which type stands for a shard's mob, the mark they carry, and no babies.

use mod_api::*;

const BLAZE: &str = "oxidized_shards:spawned_blaze";
const SKELETON: &str = "oxidized_shards:spawned_skeleton";
const WITHER_SKELETON: &str = "oxidized_shards:spawned_wither_skeleton";
const ZOMBIE: &str = "oxidized_shards:spawned_zombie";
const ZOMBIE_VILLAGER: &str = "oxidized_shards:spawned_zombie_villager";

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

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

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

/// Spawns a marked mob; with `keep` it never despawns. None if the game or a mod kept it out.
pub fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: &str,
    pos: [f64; 3],
    keep: bool,
) -> Option<EntityRef> {
    let entity = level.spawn_mob(host, kind, pos, SpawnReason::Spawner)?;
    if let Err(error) = CAGE_MADE.set(host, Holder::Entity(entity.id()), true) {
        log::error!("a cage's {kind} was not marked: {error:?}");
    }
    if keep
        && !host
            .mob(entity)
            .is_some_and(|mob| mob.set_persistence_required(host))
    {
        log::error!("a cage's {kind} may despawn");
    }
    Some(entity)
}

/// Whether a cage made this mob. Stores nothing on one it did not.
pub fn is_cage_made(host: &mut dyn ServerHost, entity: u32) -> bool {
    CAGE_MADE.has(host, Holder::Entity(entity)).unwrap_or(false)
}

/// What a cage's zombies are finalized with: adults, on no chicken.
fn group_for(kind: &str) -> Option<SpawnGroup> {
    matches!(kind, ZOMBIE | ZOMBIE_VILLAGER).then_some(SpawnGroup::Zombie {
        baby: false,
        jockey: false,
        tried_camel: None,
    })
}

/// A new mob is about to be finalized.
pub fn finalize_spawn(_: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
    if let Some(group) = group_for(event.kind) {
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
        assert_eq!(group_for(ZOMBIE), Some(adult.clone()));
        assert_eq!(group_for(ZOMBIE_VILLAGER), Some(adult));
        for kind in [BLAZE, SKELETON, WITHER_SKELETON, "minecraft:zombie"] {
            assert_eq!(group_for(kind), None);
        }
    }
}
