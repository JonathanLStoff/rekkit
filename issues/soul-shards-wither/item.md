---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Wither skeleton of the cage in burn_in_daylight

Add oxidized_shards:spawned_wither_skeleton to mods/oxidized_shards/content/data/minecraft/tags/entity_type/burn_in_daylight.json (in the form the file's other entries have). Vanilla 26.4.1 lists minecraft:wither_skeleton there itself, and the spec puts each type in every vanilla tag that names its template.

Covers: spawned_wither_skeleton
Files: mods/oxidized_shards/content/data/minecraft/tags/entity_type/burn_in_daylight.json
Done when: `make check-mods MOD=oxidized_shards` passes. contract-check still finds no sprites until the texture tickets are in: that does not make this ticket partial.

## Comments

### 2026-12-28T17:40:04Z · @content-author

[content-author] done: Added oxidized_shards:spawned_wither_skeleton to the burn_in_daylight entity type tag.
Files: mods/oxidized_shards/content/data/minecraft/tags/entity_type/burn_in_daylight.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys (1 tag entry). CHECK: make check-mods MOD=oxidized_shards pass; contract-check OWNER=content-author pass; content-gen wrote 0 files, kept 26. MISSING: none. The burning itself was not tested in game.

## Resolution

### 2026-12-28T17:40:04Z · @conductor

Added oxidized_shards:spawned_wither_skeleton to the burn_in_daylight entity type tag.
