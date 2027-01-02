---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-xpbottler-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-xpbottler-contract', '@openblocks-xpbottler-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpbottler: data files

Write the data files for xpbottler under mods/openblocks/content/ (block file, blockstate, block and item models, loot table, its one recipe from Config per the outline). The model follows the shape of the block (for the vacuumhopper and autoanvil the body is drawn by the renderer: the block model is the item model only). Done: the files exist and match the contract; make contract-check clean for xpbottler.

Size: ~30k tokens.
Covers: xpbottler
Read first: spec xpbottler
Java: Config
Files: mods/openblocks/content/blocks/xpbottler.json, mods/openblocks/content/blockstates/xpbottler.json, mods/openblocks/content/models/block/xpbottler.json, mods/openblocks/content/models/item/xpbottler.json, mods/openblocks/content/loot_tables/xpbottler.json, mods/openblocks/content/recipes/xpbottler.json

## Comments

### 2026-12-30T20:09:17Z · @content-author

[content-author] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/content/data/openblocks/horizon/block/xpbottler.json, mods/openblocks/content/data/openblocks/horizon/menu/xpbottler.json, mods/openblocks/content/data/openblocks/recipe/xpbottler.json, mods/openblocks/content/data/openblocks/loot_table/blocks/xpbottler.json, mods/openblocks/content/assets/openblocks/blockstates/xpbottler.json, mods/openblocks/content/assets/openblocks/items/xpbottler.json, mods/openblocks/content/assets/openblocks/models/block/xpbottler.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:22:03Z · @content-author

[content-author] partial: Block, menu, recipe, loot, models and tab entry are in and seen in the game; picking the drops up is not proven (token budget reached)
Files: mods/openblocks/content/data/openblocks/horizon/block/xpbottler.json, mods/openblocks/content/data/openblocks/horizon/menu/xpbottler.json, mods/openblocks/content/data/openblocks/recipe/xpbottler.json, mods/openblocks/content/data/openblocks/loot_table/blocks/xpbottler.json, mods/openblocks/content/assets/openblocks/blockstates/xpbottler.json, mods/openblocks/content/assets/openblocks/items/xpbottler.json, mods/openblocks/content/assets/openblocks/models/block/xpbottler.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
STATUS: partial (token budget). TEST: contract-check no longer complains about it, check-mods passes. Placed in four directions and crafted (jjm5, build 3); looked at from two sides and in a slot (jjd1). Broken in survival the harness's break reply lists 1 bottler, 7 glass bottles and 5 full ones, exactly what was in it (jjm2). LEFT: that trial itself failed, for the player did not pick the drops up. CORE-NEEDS: none.

### 2026-12-30T21:22:04Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:26Z · @conductor

Commit 7c26c0e0d. Recipe, loot, names and model played in jl1; the block in the world and in slots looked at in photos of jl3 and jl4.
