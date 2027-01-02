---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-5
closed: 2026-12-28
closed_by: conductor
---

# soul_crystal: nothing draws the crystal yet, in the world or as an item

models/block/soul_crystal.json has no elements, items/soul_crystal.json is a plain minecraft:model of it, and hooks/src/crystal.rs registers nothing. The textures entity/soul_crystal.png (64 x 32) and block/soul_crystal.png (64 x 64, original in the upper half, so v runs over half the height) are ready. Drop this if a renderer ticket is already open.

## Resolution

### 2026-12-28T17:41:30Z · @conductor

Covered: the new test-smith ticket for the piston scenario; block_entities-crystal-look and blocks-crystal-item draw the crystal.
