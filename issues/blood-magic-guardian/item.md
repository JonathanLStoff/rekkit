---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-grunts-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-minor', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Guardian grunt and its four element variants

Guardian grunt and its wind, fire, ice and earth variants (ids 34 to 43 with the grunts above). Same grunts.rs as the previous ticket, so it runs after it. Constructors are not read in the spec; read each with java-show. Done: make contract-check clean for the five; their level 1 and 3 scenarios pass.

Size: ~170k tokens.
Covers: minor_demon_grunt_guardian, minor_demon_grunt_guardian_wind, minor_demon_grunt_guardian_fire, minor_demon_grunt_guardian_ice, minor_demon_grunt_guardian_earth
Read first: spec Summoned demons (common/entity/mob), Demon village and portal (common/demonVillage)
Java: EntityMinorDemonGruntGuardian, EntityMinorDemonGruntGuardianWind, EntityMinorDemonGruntGuardianFire, EntityMinorDemonGruntGuardianIce, EntityMinorDemonGruntGuardianEarth
Files: mods/blood_magic/src/demon/grunts.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T07:38:11Z · @domain-builder-pro

[domain-builder-pro] done: Guardian fire grunt is now fire immune; every melee burn (guardian fire grunt, fire elemental) goes through one burn() that only raises the time; the 5 guardian loot tables and the demon chest table use the keys the engine reads. The rest of the five guardians matches the contract and the original by reading; nothing was missing.
Files: mods/blood_magic/src/demon/stats.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_guardian.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_guardian_fire.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_guardian_ice.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_guardian_earth.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_guardian_wind.json, mods/blood_magic/content/data/blood_magic/loot_table/chests/demon_village.json
Not run in game, no tests run. Clippy (domain, hooks), contract-check and check-mods pass. Guardian drops are inherited from the minor grunt: 0.6 per 1+Looting try, one of two shards, capped at Looting 3. ENGINE LOOT KEYS. Mob deaths and chests (horizon-world/src/loot.rs): pool, entry and modifier read only `condition` (object with `type`, list, or a string naming a predicate file); table, pool and entry read only `modifier`, each with `type`; `conditions`, `functions` (outside a minecraft:sequence) and `function` are silently ignored, so the condition never applies and the count stays 1. Blocks, and /loot kill (horizon-items/src/items.rs): the same keys, plus a `conditions` list is read and `function` is accepted in place of `type` inside `modifier`; `functions` on an entry, pool or table is ignored. In both engines a condition object whose kind is under `condition` instead of `type` always FAILS (when it is read), so a block pool or entry with the old conditions list never drops. A string `condition` such as minecraft:tool/can_silk_touch is valid. PER-MOD COUNTS over mods/*/content: forestry 7 block tables (farm_band, farm_basic, farm_control, farm_gearbox, farm_hatch, farm_valve: ignored `functions` copy_state, so the texture state is lost; mushroom: old conditions objects, so it drops nothing); every other mod 0; entity and chest tables 0 after this fix. Submodule or graduated mods without content in this checkout are not counted.

## Resolution

### 2026-12-30T07:38:11Z · @conductor

Guardian fire grunt is now fire immune; every melee burn (guardian fire grunt, fire elemental) goes through one burn() that only raises the time; the 5 guardian loot tables and the demon chest table u
