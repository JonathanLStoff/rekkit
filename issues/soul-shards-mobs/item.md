---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-content-tags
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-11', '@soul-shards-contracts-14', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Mobs that give souls: three entity type tags

The three tags of the table, minecraft: ids, gives_souls naming the other two by #. Add nothing that is not in the table. Done: check-mods is clean and the 23 kinds are in gives_souls.

Size: ~30k tokens.
Covers: shard_types
Read first: spec Souls by mob
Files: mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/gives_souls.json, mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/home_nether.json, mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/home_end.json

## Comments

### 2026-12-28T16:46:47Z · @content-author

[content-author] done: Three entity type tags written from the spec table: home_nether (5), home_end (1), gives_souls (both by # plus 17), 23 kinds in all; check-mods passes.
Files: mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/gives_souls.json, mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/home_nether.json, mods/oxidized_shards/content/data/oxidized_shards/tags/entity_type/home_end.json, mods/oxidized_shards/content/assets/oxidized_shards/lang/en_us.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 1 (itemGroup.oxidized_shards.oxidized_shards, written by content-gen, not by hand), entity type tags 3. CHECK: make check-mods MOD=oxidized_shards pass. make contract-check MOD=oxidized_shards OWNER=content-author FAILS with 10 problems, none about shard_types: soul_cage, soul_crystal, soul_forge, blank_soul_shard, corrupted_essence, corrupted_fragment, corrupted_ingot, soul_shard, vile_dust, vile_sword are 'in the contract, not in the port'. They are outside this ticket and were not touched; I did not check which tickets cover them. The 12 shard_types scenarios were not run: whether a kill gives a soul is untested here. MISSING: none for this ticket; Thaumcraft's entBrainyZombie and entFirebat are left out as the spec says.

## Resolution

### 2026-12-28T16:46:47Z · @conductor

Three entity type tags written from the spec table: home_nether (5), home_end (1), gives_souls (both by # plus 17), 23 kinds in all; check-mods passes.
