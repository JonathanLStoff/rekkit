### Spawned mobs in the original
`EntitySpawnedBlaze`, `EntitySpawnedSkeleton`, `EntitySpawnedZombie`, made only by `TESoulCage#g`. `SoulShards#init` registers them with ids 1 to 3, tracking 160 blocks, every 5 ticks. No spawn egg, natural spawning, own texture or name. Corrections and additions to 3.4:
- **Blaze** (`#a`, the drops): `nextInt(2 + Looting)` blaze rods, so 0 to 1 + Looting, whoever killed it. Vanilla's blaze needs a recent hit by a player. Its experience still does.
- **Skeleton** (`#bG`, first setup), no flag: random armour and a bow, always. Vanilla 1.4.7 made 4 in 5 of the Nether's skeletons wither skeletons; this one never.
- **Skeleton, special**: wither skeleton, stone sword, melee, no random armour.
- **Zombie** (`#bG`): random armour. A villager only with the flag; vanilla's own 1 in 20 is gone. Never a baby.
- All else is vanilla's: picking up items by difficulty, a pumpkin on the head at Halloween (1 in 4, never dropped), health, damage, sounds, the skeleton's and zombie's drops.
- `special` is not saved in the mob: it only picks the form when the mob is made.
- The cage counts by class: only cage-made blazes, skeletons and zombies count towards its limit, special and normal together. A mob of any other kind counts wild ones too.

### Spawned mobs on Horizon
Five content entity types, `data/oxidized_shards/horizon/entity_type/<name>.json`, each `{"template": ..., "attributes": {}}`: size, model, texture, sounds, goals and attributes come from the template. The hooks declare each type's attribute row (`declare_entity_attributes`, with its template); a content file alone gives it none.

| Type | Template | Stands for | Name |
|---|---|---|---|
| `spawned_blaze` | `minecraft:blaze` | blaze | Blaze |
| `spawned_skeleton` | `minecraft:skeleton` | skeleton | Skeleton |
| `spawned_wither_skeleton` | `minecraft:wither_skeleton` | skeleton, special | Wither Skeleton |
| `spawned_zombie` | `minecraft:zombie` | zombie | Zombie |
| `spawned_zombie_villager` | `minecraft:zombie_villager` | zombie, special | Zombie Villager |

A type cannot change its template while the game runs, and today's vanilla has the special forms as types of their own: hence five for the original's three.

| Original | Replaced by |
|---|---|
| `EntitySpawnedBlaze#a` | loot table `oxidized_shards:entities/spawned_blaze`: vanilla's, without `killed_by_player` |
| `EntitySpawnedSkeleton#bG` | the template's own finalization (bow and armour, or stone sword); no hook |
| `EntitySpawnedZombie#bG` | the same, and hook `finalize_spawn`: for the two zombie types `group = Some(SpawnGroup::Zombie { baby: false, jockey: false, tried_camel: None })`, or 1 in 20 is a baby |
| `special` | the cage picks the type |
| the constructors, `registerModEntity` | the entity type files; tracking is the template's and cannot be set |

- **Loot**: a content type has its own table, empty if the file is missing. The other four hold one `minecraft:loot_table` entry for the template's table (`minecraft:entities/skeleton`).
- **Tags**: a content type is in none of vanilla's entity type tags. Without them it does not burn by day, is no undead for Smite and healing, and wither and golem treat it wrongly. Each type goes in every vanilla tag that names its template directly (`skeletons`, `zombies`, `burn_in_daylight`, `fall_damage_immune` and so on; tags nested in others follow).
- With vanilla's looting function the rods' range and average are the original's; only the spread within the range differs.

### Cage mark
How a mob is known as cage-made. The original: `getEntityData()` boolean `mobcage`, set by `TESoulCage#g` on every mob before it joins the world, saved with it, read by `CommonProxy#livingDeath`.
- Port: `static CAGE_MADE: AttachmentType<bool>`, namespace `oxidized_shards`, name `mobcage`, default false, with a codec (saved with the mob), `copy_on_death: false`, `sync: false`. It works on vanilla's and other mods' mobs alike.
- Set: `level_spawn_mob` (`SpawnReason::Spawner`) returns a handle; `set(host, Holder::Entity(id), true)` in the same call, before the mob can be hit.
- Read: in `living_death`, `has(host, Holder::Entity(event.entity))`. `get` would store the default on every mob killed.
- The five `spawned_*` types give no souls even unmarked (from `/summon`): the list of 2.2 holds the vanilla ids only, in the original too.
- **Children are not marked**: the small slimes and magma cubes of a cage-made one give souls, as in the original. `mob_split` is not used.
- **Conversions differ**: Horizon copies attachments with a codec to the new mob, so a cage-made pig struck by lightning gives no souls. In the original the new mob had no mark. Kept: it is the mark's purpose.
- Not a vanilla entity tag: `/tag` and other mods could clear it.

### Cage mob functions
`mods/oxidized_shards/hooks/src/spawned_mobs.rs`, used by the cage (2.6) and the soul collection (2.1):
- `kind_for(mob, special) -> kind`: blaze, skeleton and zombie to the five types above, any other mob unchanged.
- `counts_as(kind) -> kinds`: what the cage's limit counts. The two skeleton types together, the two zombie types together, else the kind itself.
- `spawn(host, level, kind, pos, keep) -> Option<handle>`: spawns, marks, and with `keep` (tier 3 and up) calls `mob_set_persistence_required`.
- `is_cage_made(host, entity) -> bool`.
- `finalize_spawn(event)`: the zombie rule above, only for `oxidized_shards:` kinds.
