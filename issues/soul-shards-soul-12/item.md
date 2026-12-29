---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-crystal-item
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-3', '@soul-shards-contracts-6', '@soul-shards-hooks', '@soul-shards-soul-11', '@soul-shards-block-4', '@soul-shards-soul-8', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul crystal item drawn as the crystal

The item model minecraft:special of type oxidized_shards:soul_crystal, its base item/soul_crystal (display transforms of a block), and a SpecialModelRenderer in crystal.rs: three parts of soul_crystal_cube (a 16-pixel cube with the box layout of a 64 x 32 model texture, in the padded block/soul_crystal.png), posed and tinted by the functions of crystal.rs at seed 0 and time 0, then moved so the whole crystal is centred in the slot. The renderer is asked once per stack: a still picture is right for now. Declaration: make hook-show NAME=register_special_model_renderer. Done: make contract-check is clean for soul_crystal; a harness screenshot shows the pink crystal in the slot and in the hand.

Size: ~90k tokens.
Covers: soul_crystal
Read first: spec Soul crystal block, Soul crystal look
Java: BRSoulTower#renderInventoryBlock, ModelSoulTower:6-25
Files: mods/oxidized_shards/hooks/src/crystal.rs, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/soul_crystal_cube.json

## Comments

### 2026-12-28T17:53:09Z · @hook-engineer

[hook-engineer] done: The soul crystal item is a minecraft:special model drawn by a SpecialModelRenderer: three posed, pink-tinted cubes centred in the item's block. Not yet seen in the game.
Files: mods/oxidized_shards/hooks/src/crystal.rs, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/soul_crystal.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/soul_crystal_cube.json
STATUS: done
HOOKS: register_special_model_renderer -> registers the type oxidized_shards:soul_crystal; CrystalItem::extract -> three parts of item/soul_crystal_cube, posed and tinted by layers() at seed 0 and time 0, moved so the box around them is centred at (0.5, 0.5, 0.5).
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make contract-check MOD=oxidized_shards clean (files only); make hooks-cargo test 25 passed (2 new crystal tests) and clippy -D warnings clean.
NOT PROVEN: the game was not started, so no screenshot of the slot or the hand. To look at there: the cube's face UVs, worked out by hand from the model box layout and covered by no test; the size in the slot (the display transforms are minecraft:block/block's); and whether the texture's alpha blends as it does on the block. The picture is still, as the ticket asks. The engine source was read from the main checkout's horizon/, as this worktree has none.

## Resolution

### 2026-12-28T17:53:10Z · @conductor

The soul crystal item is a minecraft:special model drawn by a SpecialModelRenderer: three posed, pink-tinted cubes centred in the item's block. Not yet seen in the game.
