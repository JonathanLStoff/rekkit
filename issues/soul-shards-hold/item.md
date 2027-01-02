---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Hold the vile sword as a tool

mods/oxidized_shards/content/assets/oxidized_shards/models/item/vile_sword.json: parent minecraft:item/handheld in place of minecraft:item/generated, so the sword is held as a tool (ItemCorruptedSword extends the vanilla sword). Nothing else in the file changes.

Covers: vile_sword
Files: mods/oxidized_shards/content/assets/oxidized_shards/models/item/vile_sword.json
Done when: `make check-mods MOD=oxidized_shards` passes. contract-check still finds no sprites until the texture tickets are in: that does not make this ticket partial.

## Comments

### 2026-12-28T17:32:21Z · @content-author

[content-author] done: vile_sword item model now has parent minecraft:item/handheld, so the sword is held as a tool.
Files: mods/oxidized_shards/content/assets/oxidized_shards/models/item/vile_sword.json
STATUS: done. COUNTS: 0 blocks, 1 item (model parent only), 0 recipes, 0 loot tables, 0 lang keys. CHECK: make check-mods MOD=oxidized_shards pass. content-gen: 0 files written, 26 kept; it did not revert the edit. contract-check OWNER=content-author fails with 19 problems, all 'no soulshards-b.png / soulshards-i.png in the archives of asset-map.json' (12 block faces, 7 item icons, vile_sword's icon included): the missing sprites the ticket says wait on the texture tickets. Not checked in game. MISSING: none.

## Resolution

### 2026-12-28T17:32:21Z · @conductor

vile_sword item model now has parent minecraft:item/handheld, so the sword is held as a tool.
