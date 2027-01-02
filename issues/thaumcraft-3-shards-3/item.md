---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-shards
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-shards', '@thaumcraft-3-shards-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Shards: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). One sprite tinted by six colours. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~150k tokens.
Covers: air_shard, fire_shard, water_shard, earth_shard, vis_shard, dull_shard
Read first: spec Resources and shards
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/air_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/fire_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/water_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/earth_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/vis_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/dull_shard.json

## Comments

### 2026-12-28T06:18:04Z · @content-author

[content-author] done: Six shard items authored (stack 64, common, one sprite tinted per shard). check-mods passes; contract-check still lists one icon line per shard because the checker cannot find ss_core.png, a mod-wide problem outside these files.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/air_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/fire_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/water_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/earth_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/vis_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/dull_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/air_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/fire_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/water_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/earth_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/vis_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/dull_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 6 items, 0 recipes, 0 loot tables, 6 lang keys (already present, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check MOD=thaumrust_3 OWNER=content-author FAILS: 327 problems mod-wide; for these items exactly six, all 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'. No name, stack size or durability problem is listed for them. Because the checker could not compare the icons, I compared them by hand: all six PNGs are pixel-identical to ss_core.png#178 in assets/direwolf20/mods/Thaumcraft.zip. Tints are minecraft:constant on layer0 from the contract's BlockCustomOreItem.colors[1..6]; the tint is not checked by any tool I ran and was not seen in game. Rarity: ItemShard overrides none, so common. Tags: none added, the brief names none. Creative-tab entries were written by content-gen. The 12 L4 crucible scenarios were not run (step 8). MISSING: none.

## Resolution

### 2026-12-28T06:18:04Z · @conductor

Six shard items authored (stack 64, common, one sprite tinted per shard). check-mods passes; contract-check still lists one icon line per shard because the checker cannot find ss_core.png, a mod-wide
