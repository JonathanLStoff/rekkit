---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-content-materials
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-9', '@soul-shards-contracts-12', '@soul-shards-contracts-10', '@soul-shards-contracts-13', '@soul-shards-scaffold', '@soul-shards-spawned']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Materials and blank shard: item files

Five plain items: a neutral template (no food, fuel or placing), max stack 64, common. The names are already in en_us.json. Done: check-mods is clean for them and /give gives each.

Size: ~50k tokens.
Covers: vile_dust, corrupted_essence, corrupted_fragment, corrupted_ingot, blank_soul_shard
Read first: spec Materials, Blank soul shard
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/item/vile_dust.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_essence.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_fragment.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_ingot.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/blank_soul_shard.json

## Comments

### 2026-12-28T16:53:45Z · @content-author

[content-author] done: Five plain item files written and check-mods passes; contract-check still fails on their icons because no asset map or textures exist yet, and /give was not run.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/item/vile_dust.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_essence.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_fragment.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/corrupted_ingot.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/blank_soul_shard.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/vile_dust.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/corrupted_essence.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/corrupted_fragment.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/corrupted_ingot.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/blank_soul_shard.json, mods/oxidized_shards/content/assets/oxidized_shards/items/vile_dust.json, mods/oxidized_shards/content/assets/oxidized_shards/items/corrupted_essence.json, mods/oxidized_shards/content/assets/oxidized_shards/items/corrupted_fragment.json, mods/oxidized_shards/content/assets/oxidized_shards/items/corrupted_ingot.json, mods/oxidized_shards/content/assets/oxidized_shards/items/blank_soul_shard.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json
COUNTS: blocks 0, items 5, recipes 0, loot tables 0, lang keys 0 new (all five already in en_us.json). CHECK: make check-mods MOD=oxidized_shards pass. make contract-check OWNER=content-author FAILS with 10 problems: 5 are 'icon: no soulshards-i.png in the archives of asset-map.json' for this ticket's items; 5 are 'in the contract, not in the port' for soul_cage, soul_crystal, soul_forge, soul_shard and vile_sword, outside this ticket. No oxidized_shards asset map was found and content/assets/oxidized_shards has no textures folder, so the generated models name textures that do not exist yet. Template is minecraft:paper (already used for applied_energistics:blank_pattern), stack 64, common. NOT TESTED: /give in a running game, and the recipe and kill scenarios. MISSING: none of the five items.

## Resolution

### 2026-12-28T16:53:45Z · @conductor

Five plain item files written and check-mods passes; contract-check still fails on their icons because no asset map or textures exist yet, and /give was not run.
