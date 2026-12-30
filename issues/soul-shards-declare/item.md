---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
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

# oxidized_shards: declare the menu type oxidized_shards:soul_forge in content

The forge's container names the menu oxidized_shards:soul_forge, but mods/oxidized_shards/content/data/oxidized_shards/horizon/menu/ does not exist. Other mods declare theirs there (equivalent_rust_2's dark_matter_furnace.json: slots, data_slots). It needs menu/soul_forge.json with {"slots": 3, "data_slots": 4}. Content is not the hook-engineer's to edit. I expect the GUI, gauge and shift-click scenarios to fail until it is there; check-mods does not notice it is missing.

## Comments

### 2026-12-28T18:08:45Z · @conductor

Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/menu/soul_forge.json. Done when: the file is there and make check-mods MOD=oxidized_shards passes. Scenarios are played in step 8, that does not make this ticket partial.

### 2026-12-28T18:13:50Z · @content-author

[content-author] done: Declared the menu type oxidized_shards:soul_forge (3 slots, 4 data slots) in content.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/menu/soul_forge.json
STATUS: done. COUNTS: 1 menu type; no blocks, items, recipes, loot tables or lang keys changed (content-gen wrote 0, kept 26). CHECK: make check-mods MOD=oxidized_shards pass; make contract-check OWNER=content-author pass (files only). MISSING: none. The slot counts are the ticket's; the shape matches equivalent_rust_2's dark_matter_furnace.json. The GUI, gauge and shift-click scenarios were not played (step 8). The file is new and not committed.

## Resolution

### 2026-12-28T18:13:51Z · @conductor

Declared the menu type oxidized_shards:soul_forge (3 slots, 4 data slots) in content.
