---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-village_highlighter-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-village-highlighter', '@openblocks-village-highlighter-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Village highlighter: block, blockstate, models, loot and recipe files

Write the data of the village highlighter: block.json (id village_highlighter, rock material, not opaque), blockstate.json (FOUR_DIRECTIONS), model.json (main 16 by 14 by 14 at y 2, step 4 by 1 by 2 at (0, 15, -8), roof 12 by 2 by 10 at y 0; texture 128 by 64 from base), item_model.json, loot_table.json, recipe.json (shaped: www / wew / ccc with minecraft:planks, minecraft:emerald and c:cobblestones, output 1). Done: make contract-check is clean for the data the contract covers.

Size: ~60k tokens.
Covers: village_highlighter
Read first: spec village_highlighter, For base
Java: ModelVillage#render
Files: mods/openblocks/content/village_highlighter/block.json, mods/openblocks/content/village_highlighter/blockstate.json, mods/openblocks/content/village_highlighter/model.json, mods/openblocks/content/village_highlighter/item_model.json, mods/openblocks/content/village_highlighter/loot_table.json, mods/openblocks/content/village_highlighter/recipe.json

## Comments

### 2026-12-30T04:40:03Z · @content-author

[content-author] partial: Village highlighter data: ModelVillage as a block model, four directions, item, recipe, loot
Files: mods/openblocks/content/data/openblocks/horizon/block/village_highlighter.json, mods/openblocks/content/assets/openblocks/blockstates/village_highlighter.json, mods/openblocks/content/assets/openblocks/items/village_highlighter.json, mods/openblocks/content/data/openblocks/recipe/village_highlighter.json, mods/openblocks/content/data/openblocks/loot_table/blocks/village_highlighter.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/models/block/village_highlighter.json, mods/openblocks/content/assets/openblocks/models/item/village_highlighter.json
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 3 of 3 passed. From the contract as it is: 1 of 3, the other 2 by contract mistakes (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Looked at in the drawn game: the block facing north and west, in the hand and in the slot.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 4 scenarios pass (rs2, rsa); picture looked at.
