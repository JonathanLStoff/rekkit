---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-ropeladder-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-ropeladder-contract', '@openblocks-ropeladder-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: ropeladder: data files (content)

Write the data files for ropeladder under mods/openblocks/content/ (block or item file, blockstate, models, item model, loot table, recipes; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~40k tokens.
Covers: ropeladder
Read first: spec ropeladder
Files: mods/openblocks/content/blocks/ropeladder.json, mods/openblocks/content/blockstates/ropeladder.json, mods/openblocks/content/models/block/ropeladder.json, mods/openblocks/content/models/item/ropeladder.json, mods/openblocks/content/loot_tables/ropeladder.json, mods/openblocks/content/recipes/ropeladder.json

## Comments

### 2026-12-30T05:09:48Z · @content-author

[content-author] done: Rope ladder: thin double-sided quad, shapes for each kind of entity, loot, recipe, flat item
Files: mods/openblocks/content/data/openblocks/horizon/block/ropeladder.json, mods/openblocks/content/assets/openblocks/blockstates/ropeladder.json, mods/openblocks/content/assets/openblocks/models/block/ropeladder.json, mods/openblocks/content/assets/openblocks/items/ropeladder.json, mods/openblocks/content/data/openblocks/loot_table/blocks/ropeladder.json, mods/openblocks/content/data/openblocks/recipe/ropeladder.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/models/item/ropeladder.json, mods/openblocks/content/data/minecraft/tags/block/washed_away_by_fluids.json
content-gen's blockstate turned the rope to the wrong side (north unrotated) and gave a box; both written by hand from BlockRopeLadderRenderer: one plane at 1/64, both sides. The item is the flat texture (renderIdFlat has no 3D item). Outline 1/64, collision 1/16 for players, items and other things, none for mobs. Breaks when a piston pushes it and is washed away by water (Material.circuits): the tag file washed_away_by_fluids is new. make check-mods FAILS on this file for a key the engine knows, see the follow_up. Looked at in two drawn pictures: right.

## Resolution

### 2026-12-30T05:09:49Z · @conductor

Rope ladder: thin double-sided quad, shapes for each kind of entity, loot, recipe, flat item
