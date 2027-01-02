---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-map-recipes
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-empty-map-4', '@openblocks-map-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Map clone and map resize recipes: result from the inputs

Two custom recipes, matched by the grid's items (look for a mod's own crafting recipe with make hook-find TEXT="recipe" first). Clone: exactly two items, one empty map and one height map, the record VALID, both scales equal; result a copy of the height map (same id) count 2, both inputs used up. Resize: corners empty, some column with map_memory, an empty map with Scale below 4 and map_memory; result the middle empty map at min(scale + 1, 4), count 1; the other cells are not checked (the original's loose match, kept). Unit tests for both matches and results. Done: the unit tests pass and the recipes craft in the game.

Size: ~70k tokens.
Covers: map_clone_recipe, map_resize_recipe
Read first: spec map_clone (`MapCloneRecipe`, two slots, shapeless, `Config.java:764-765`), map_resize (`MapResizeRecipe`, shaped 3 x 3, `Config.java:768-769`)
Java: MapCloneRecipe, MapResizeRecipe
Files: mods/openblocks/src/maps/recipes.rs, mods/openblocks/hooks/src/maps/recipes.rs

## Comments

### 2026-12-30T20:08:33Z · @domain-builder

[domain-builder] partial: Both recipes written; unit tests pass, not yet played
Files: mods/openblocks/src/maps/recipes.rs, mods/openblocks/hooks/src/maps/recipes.rs, mods/openblocks/content/data/openblocks/recipe/map_clone.json, mods/openblocks/content/data/openblocks/recipe/map_resize.json
Both recipes written; unit tests pass, not yet played. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:46Z · @domain-builder

[domain-builder] partial: Copying a height map with an empty map of the same scale.
Files: mods/openblocks/src/maps/recipes.rs, mods/openblocks/hooks/src/maps/recipes.rs
STATUS: partial (the token budget ended the work). LEFT: play again on build 3 or later: the map clone recipe scenario of the contract (passed in mapc on build 2, a double click spoilt it in mi2a). Proven on build 3: same scale only, nothing else in the grid, two maps of one number (mg4a), no copy without a record (mapf). AFTERWARDS, as in Java: both copies show one record; a copy given to a cartographer moves the middle of both and redraws both (EntityCartographer.func_130002_c line 176, MapDataBuilder.resetMap lines 38 to 62; the old drawing stays until each chunk is drawn anew). That a cartographer's change shows on a copy lying elsewhere follows from the one number and was NOT played. DIFFERENT: exactly the two items are allowed; Java stops looking once it has both and would eat anything else.

### 2026-12-30T21:28:47Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:28Z · @conductor

Commit 7c26c0e0d. Copy and resize recipes and what they refuse played in il1; code compared with MapCloneRecipe and MapResizeRecipe.
