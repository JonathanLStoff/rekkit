---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-map-items
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-empty-map-3', '@openblocks-map-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Empty map and height map: upgrade, Scale tag, tooltips, request on tooltip

The empty map: the Scale tag (0 to 4) and its tooltip 'Scale 1:N' (N = 2 to the power of Scale); upgradeToMap creates a new map id at that scale and returns a height_map of count 1 with damage = the id; the creative list of the empty map is four stacks (scales 0 to 3, the list itself is base's). The height map: damage = map id, its tooltip (Center X, Center Z of the chunk-aligned centre, Scale 1:N) when the record is valid, and a single request to the server when the record is EMPTY on this client. Done: unit tests for the upgrade and the tooltip text pass; the hook adapter builds; the item is used by the projector and the cartographer in the game.

Size: ~80k tokens.
Covers: empty_map, height_map
Read first: spec empty_map (item), height_map (item)
Java: ItemEmptyMap#upgradeToMap, ItemHeightMap
Files: mods/openblocks/src/maps/items.rs, mods/openblocks/hooks/src/maps/items.rs

## Comments

### 2026-12-30T20:08:25Z · @domain-builder

[domain-builder] partial: Upgrade, scale and tooltips written; unit tests pass, not yet played
Files: mods/openblocks/src/maps/items.rs, mods/openblocks/hooks/src/maps/items.rs
Upgrade, scale and tooltips written; unit tests pass, not yet played. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:42Z · @domain-builder

[domain-builder] partial: Empty map to height map in the cartographer, tooltips, resizing with map memory.
Files: mods/openblocks/src/maps/items.rs, mods/openblocks/src/maps/recipes.rs, mods/openblocks/hooks/src/maps/items.rs, mods/openblocks/hooks/src/maps/recipes.rs
STATUS: partial (the token budget ended the work). LEFT: nothing known; the conductor may close it. Proven on build 3: upgrade (mg5a), map memory makes a scale 2 map scale 3, keeps its name, and the largest stays (mapf). DIFFERENT: the map in the centre is the one resized (Java takes the first empty map of the middle column); scales outside 0 to 4 are clamped.

### 2026-12-30T21:28:43Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:28Z · @conductor

Commit 7c26c0e0d. Tooltips, scale and upgrade by the cartographer played in il1, il2 and jl6.
