---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-resources-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-3', '@thaumcraft-3-contract-4', '@thaumcraft-3-resources', '@thaumcraft-3-resources-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Resources 1 of 2: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Alumentum is furnace fuel for 6400 ticks. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~150k tokens.
Covers: alumentum, thaumium_ingot, quicksilver, magic_tallow, zombie_brain, amber
Read first: spec Resources and shards
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_ingot.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/quicksilver.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/magic_tallow.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/zombie_brain.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/amber.json

## Comments

### 2026-12-28T06:12:39Z · @content-author

[content-author] done: Six resource items defined; check-mods passes. contract-check still lists one icon line for each of the six: it does not find ss_world.png, which is in the archive.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_ingot.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/quicksilver.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/magic_tallow.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/zombie_brain.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/amber.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 6 items (5 new, alumentum already existed with burn_time 6400 and was not changed), 0 recipes, 0 loot tables, 6 lang keys (already present). CHECK: make check-mods MOD=thaumrust_3 pass. CONTRACT-CHECK: not clean. No name, stack size or durability problem for the six, but each has 'icon: no thaumcraft/resources/ss_world.png in the archives of asset-map.json'. The sheet is in assets/direwolf20/mods/Thaumcraft.zip (the map's source_jar), and all six textures were compared with its tiles 208 and 210-214: pixel-identical. The other content-author problems in the run (327 in all) are outside this ticket or the same archive message. Rarity common: ItemResource has no rarity override. Template iron_nugget, as the mod's other plain items. No tags: the Java's only registerOre calls are the five nuggets (Config:604-608). Scenarios not played (step 8). MISSING: none.

## Resolution

### 2026-12-28T06:12:39Z · @conductor

Six resource items defined; check-mods passes. contract-check still lists one icon line for each of the six: it does not find ss_world.png, which is in the archive.
