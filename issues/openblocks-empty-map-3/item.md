---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-empty-map-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-empty-map', '@openblocks-empty-map-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: empty_map / height_map: data files and the empty map recipe (content)

The two map items' JSON and item models (sprites empty_map and height_map), and the empty map's shaped recipe: pattern ' m ' / 'mcm' / ' m ' with m = map_memory and c = map_controller (the two base materials), result empty_map with Scale 0. The height map has no creative tab and no recipe of its own. Done: the files exist and make contract-check is clean for empty_map and height_map.

Size: ~40k tokens.
Covers: empty_map, height_map
Read first: spec empty_map (item), height_map (item), empty_map (shaped, `Config.java:772`)
Files: mods/openblocks/content/items/empty_map.json, mods/openblocks/content/items/height_map.json, mods/openblocks/content/models/item/empty_map.json, mods/openblocks/content/models/item/height_map.json, mods/openblocks/content/recipes/empty_map.json

## Comments

### 2026-12-30T20:08:21Z · @content-author

[content-author] partial: Item files, models and recipe written, not yet played
Files: mods/openblocks/content/data/openblocks/horizon/item/empty_map.json, mods/openblocks/content/data/openblocks/horizon/item/height_map.json, mods/openblocks/content/data/openblocks/recipe/empty_map.json, mods/openblocks/content/assets/openblocks/items/empty_map.json, mods/openblocks/content/assets/openblocks/items/height_map.json, mods/openblocks/content/assets/openblocks/models/item/empty_map.json, mods/openblocks/content/assets/openblocks/models/item/height_map.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Item files, models and recipe written, not yet played. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:38Z · @content-author

[content-author] partial: Empty map and height map: items, models, sprites, recipe, creative tab.
Files: mods/openblocks/content/data/openblocks/horizon/item/empty_map.json, mods/openblocks/content/data/openblocks/horizon/item/height_map.json, mods/openblocks/content/data/openblocks/recipe/empty_map.json, mods/openblocks/content/data/openblocks/recipe/map_clone.json, mods/openblocks/content/data/openblocks/recipe/map_resize.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/items/empty_map.json, mods/openblocks/content/assets/openblocks/items/height_map.json, mods/openblocks/content/assets/openblocks/models/item/empty_map.json, mods/openblocks/content/assets/openblocks/models/item/height_map.json
STATUS: partial (the token budget ended the work). LEFT: nothing known; the conductor may close it. make check-mods OK. Contract scenarios as written, run mapf: Scale tag, four map memories, height map keeps its number, 64 height maps: passed. Corrected: 64 empty maps. Pictures looked at: icon and tooltip in a slot of the empty map (1:8) and the height map (Center X, Center Z, Scale). FOR WHOEVER RUNS make content-gen: it rewrote other lines of the creative tab; I restored them.

### 2026-12-30T21:28:38Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:28Z · @conductor

Commit 7c26c0e0d. Recipes, names, stack sizes and sprites played in il1 and jl5 (64 maps with number 7 keep it).
