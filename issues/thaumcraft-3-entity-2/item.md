---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-types-carriers
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-5', '@thaumcraft-3-contract-6', '@thaumcraft-3-contract-7', '@thaumcraft-3-contract-8', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Entity types: carrying golems

Living entity types on the zombie template: name, box 0.4 x 0.95, health (10 wood, 15 the others), speed, sounds golemwood or golemstone, no experience, no natural spawn, no burning in daylight. Done: contract-check has no attribute-value problem for these golems and each can be summoned. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~80k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem
Read first: spec Engine support, Golem base entity, Wood golem entity, Clay golem entity, Stone golem entity
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wood_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/stone_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_stone_golem.json

## Comments

### 2026-12-28T03:39:01Z · @content-author

[content-author] partial: The five carrying golem entity types and their names are written and contract-check has nothing against them, but check-mods fails: the packer refuses any horizon/entity_type/ file. Summoning was not tried.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wood_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/stone_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_stone_golem.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 5 lang keys, 5 entity types. CHECK: make check-mods MOD=thaumrust_3 FAIL: 'data/thaumrust_3/horizon/ holds block/, item/, mob_effect/, creative_tab/, menu/ and fluid/*.json only'. It stops at the first file, so nothing after that rule was checked for this mod. contract-check: no problem for these five golems; the 197 content-author problems it lists for the mod are other tickets' (blocks and items not in the port yet, one sounds scenario). NOT VERIFIED: /summon and the files' load in the engine; keys were compared with horizon's EntityType struct and docs only. VALUES: box 0.4 x 0.95 (EntityGolemWorker:12), health 10 wood / 15 others, speed 0.28, armor 0 and step height 1 (contract, EntityGolemBase:33), follow_range 32 (path range, EntityGolemBase:35), ambient/hurt/death golemwood or golemstone (aY, aZ, ba), volume 0.1 (EntityGolemBase#aX:356-358). allowed_in_peaceful true, because the zombie template would vanish in Peaceful. experience_multiplier 0. No spawn data written. Daylight: the engine burns only ids in #minecraft:burn_in_daylight (horizon mobs/ai.rs burn_undead) and these are not in it. Drowning: the engine lets a type breathe under water when its template does. No loot table: the engine rolls thaumrust_3:entities/<name>, not the zombie's, and none exists. Names from Config.java:722-743. MISSING: none.

## Resolution

### 2026-12-28T03:40:46Z · @conductor

Accepted: the five entity types pass the packer now that it knows horizon/entity_type/. Summoning is tried in step 8.
