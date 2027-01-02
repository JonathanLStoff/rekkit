---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-vacuumhopper-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-vacuumhopper-contract', '@openblocks-vacuumhopper-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: vacuumhopper: data files

Write the data files for vacuumhopper under mods/openblocks/content/ (block file, blockstate, block and item models, loot table, its one recipe from Config per the outline). The model follows the shape of the block (for the vacuumhopper and autoanvil the body is drawn by the renderer: the block model is the item model only). Done: the files exist and match the contract; make contract-check clean for vacuumhopper.

Size: ~30k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: Config
Files: mods/openblocks/content/blocks/vacuumhopper.json, mods/openblocks/content/blockstates/vacuumhopper.json, mods/openblocks/content/models/block/vacuumhopper.json, mods/openblocks/content/models/item/vacuumhopper.json, mods/openblocks/content/loot_tables/vacuumhopper.json, mods/openblocks/content/recipes/vacuumhopper.json

## Comments

### 2026-12-30T20:08:55Z · @content-author

[content-author] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/content/data/openblocks/horizon/block/vacuumhopper.json, mods/openblocks/content/data/openblocks/horizon/menu/vacuumhopper.json, mods/openblocks/content/data/openblocks/recipe/vacuumhopper.json, mods/openblocks/content/data/openblocks/loot_table/blocks/vacuumhopper.json, mods/openblocks/content/assets/openblocks/blockstates/vacuumhopper.json, mods/openblocks/content/assets/openblocks/items/vacuumhopper.json, mods/openblocks/content/assets/openblocks/models/block/vacuumhopper.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/models/item/vacuumhopper.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:35Z · @content-author

[content-author] partial: Block, menu, recipe, loot, models, atlas and tab entries are in and seen in the game; the drops of a full one broken by a player are not cleared up (token budget reached)
Files: mods/openblocks/content/data/openblocks/horizon/block/vacuumhopper.json, mods/openblocks/content/data/openblocks/horizon/menu/vacuumhopper.json, mods/openblocks/content/data/openblocks/recipe/vacuumhopper.json, mods/openblocks/content/data/openblocks/loot_table/blocks/vacuumhopper.json, mods/openblocks/content/assets/openblocks/blockstates/vacuumhopper.json, mods/openblocks/content/assets/openblocks/items/vacuumhopper.json, mods/openblocks/content/assets/openblocks/models/block/vacuumhopper.json, mods/openblocks/content/assets/openblocks/models/item/vacuumhopper.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
STATUS: partial (token budget). TEST: check-mods passes. Crafted (jjm2), drops itself (jjm2, jjm3), collision top at 0.99 (jjm5), looked at in a slot (jjd1). contract-check still says 'the model draws nothing' for its six faces, as for the cannon: the block entity draws it. LEFT: see 'explain the drop count' in openblocks-vacuumhopper-block. CORE-NEEDS: none.

### 2026-12-30T21:21:35Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Recipe, loot, names and model played in jl1; model with valves looked at in jl3 and jl4.
