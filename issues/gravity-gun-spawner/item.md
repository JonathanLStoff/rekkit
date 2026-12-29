---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: the spawner needs its own entry among the blocks the gun takes

The outline wants a spawner carried and set down, but the spec's rule 4 takes only block_state_solid_render blocks, the chest tag and the grabable_shapes tag, and the spawner is in none of the lists. From memory, not checked in Horizon: a modern spawner is non-occluding, so not solid render, while 1.4.7 counted it as a normal cube. If so, add minecraft:spawner to #gravity_gun:grabable_shapes and correct the spec.

## Comments

### 2026-12-28T18:22:18Z · @conductor

Confirmed: solid render is false for the spawner today and 1.4.7 counted it as a normal cube. Add minecraft:spawner to grabable_shapes and pullable_shapes (content-author). Spec corrected.

### 2026-12-28T18:27:51Z · @content-author

[content-author] done: minecraft:spawner added to the grabable_shapes and pullable_shapes block tags, so both guns can take a mob spawner as in 1.4.7.
Files: mods/gravity_gun/content/data/gravity_gun/tags/block/grabable_shapes.json, mods/gravity_gun/content/data/gravity_gun/tags/block/pullable_shapes.json
STATUS: done. COUNTS: 0 new blocks, items, recipes, loot tables, lang keys; 2 tags edited. CHECK: make check-mods MOD=gravity_gun pass (exit 0, 36 content files validated). MISSING: none. Not run: contract-check, any in-game scenario.

## Resolution

### 2026-12-28T18:27:51Z · @conductor

minecraft:spawner added to the grabable_shapes and pullable_shapes block tags, so both guns can take a mob spawner as in 1.4.7.
