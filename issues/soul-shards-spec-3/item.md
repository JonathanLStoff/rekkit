---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- step:1
- mod:oxidized_shards
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: spec part items

## Description

## Comments

### 2026-12-28T15:11:29Z · @spec-writer

[spec-writer] done: Items part written: 7 items of 7 registered, 6 recipes of 6, mob list settled (pk is the wolf), 15 tickets; the plan check is clean for this part.
Files: planning/mods/oxidized_shards.parts/items.md, planning/mods/oxidized_shards.parts/items.features.json, planning/mods/oxidized_shards.tickets/items.json
STATUS: done
SPEC: planning/mods/oxidized_shards.parts/items.md
COUNTS (registered, outlined): items 7, 7; crafting and furnace recipes of SoulShards#init 6, 6; mobs that give souls 23 (21 vanilla, 2 Thaumcraft), 21 outlined as 23 modern kinds, Thaumcraft's 2 left out (no type to name). Unregistered item classes 3, not outlined.
TICKETS: 15 tickets, 1270k tokens. Keys depended on in other parts: entities-cage-mobs, block_entities-cage-hooks, block_entities-tests-forge-a, block_entities-tests-forge-b.
CHECK: clean for this part. The two lines left (soul_stealer, settings: no ticket) belong to the other part.
SETTLED: Q2: pk is the wolf (Twilight Forest's EntityTFHostileWolf in the same pack extends pk); ten of the class names are proved by superclasses, the rest by alphabetical order between them. The list of 2.2 is right. Shard: one sprite in every state; tooltip, bar and tab entries in the part file. Vile sword: iron material (250 uses, 6 damage, enchantability 14), repaired with corrupted ingots.
FROM KNOWLEDGE OF 1.4.7, not in our archives: the iron material's numbers, the damage bar, the grey tooltip, and creative mode putting the used stack back (so in creative a shard is kept and an absorbed spawner gives no souls).
FOR THE OTHER PARTS: items-collection already covers HandlerForgeEvents/CommonProxy#livingDeath, and items-recipes all six recipes, soul_forge and soul_cage too: the other and blocks parts must not repeat them. The other part still needs tickets for soul_stealer, settings (between_Tiers; items-shard-hooks uses 200 until then) and the lib.rs files, which must have mod shard, mod collection and hand on living_death and anvil_update. The cage's drop should use shard::stack_of (after items-shard-hooks). asset-map.json is edited by items-textures: a blocks textures ticket must be ordered after or before it.
MAP CORRECTIONS (shared file, not edited): section 9: build_creative_mode_tab_contents is not needed, a tab file takes stacks with components; add is_combine_repairable, can_grindstone_repair, anvil_update. Q2 can be closed.
CAGE: the original reads the redstone signal when the cage is filled (ItemShard, te.signal = ...). The block_entities part says it is read only on a neighbour's change; its cage-hooks fill() should read it.
HORIZON: no gap found. is_combine_repairable, can_grindstone_repair, anvil_update, component_types and player_update_inventory_slot are used by none of our mods yet, so they are untried.
TOOLING: java-find exits 1 when nothing matches, which stops a chained command; no other problem in shared tooling.
HOOKS: tooltip, use_on, is_combine_repairable, can_grindstone_repair, anvil_update, living_death
CORE: none
OPEN: 0

## Resolution

### 2026-12-28T15:11:30Z · @conductor

Items part written: 7 items of 7 registered, 6 recipes of 6, mob list settled (pk is the wolf), 15 tickets; the plan check is clean for this part.
