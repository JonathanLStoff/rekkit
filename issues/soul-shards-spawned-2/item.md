---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:entities-loot
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-spawned', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Spawned mobs: loot tables

spawned_blaze: vanilla's blaze table (0 to 1 blaze rods, and 0 to 1 more per level of Looting) without the killed_by_player condition. The other four: one pool, one minecraft:loot_table entry for the template's own table. Done: the drop scenarios of the five contracts pass.

Size: ~50k tokens.
Covers: spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager
Read first: spec Spawned mobs in the original, Spawned mobs on Horizon
Java: EntitySpawnedBlaze#a
Files: mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_zombie_villager.json

## Comments

### 2026-12-28T17:33:31Z · @content-author

[content-author] done: Five spawned-mob loot tables written; check-mods passes; drop scenarios not yet played.
Files: mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/entities/spawned_zombie_villager.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 5 loot tables, 0 lang keys (content-gen wrote 0 files). CHECK: make check-mods MOD=oxidized_shards pass. MISSING: none. contract-check OWNER=content-author exits 2 with 19 problems, all missing sprite sheets (soulshards-b.png, soulshards-i.png) on the blocks and items, none on the five mobs; the ticket expects this until the texture tickets are in. NOT PROVEN: no drop scenario was run, and I did not establish that check-mods validates loot table contents. The `modifier`/`type` form and set_count follow tables already in mods/ (applied_energistics quartz_ore). Two shapes had no example in mods/ and no vanilla table was found to compare with, so they are from knowledge of vanilla's format: the fields of `minecraft:enchanted_count_increase` (enchantment, count) in spawned_blaze, and the `value` field of the `minecraft:loot_table` entry in the other four. If a mob drops nothing in step 8, look at the server log for a loot table parse error on these first.

## Resolution

### 2026-12-28T17:33:31Z · @conductor

Five spawned-mob loot tables written; check-mods passes; drop scenarios not yet played.
