---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-bigbutton-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-big-button', '@openblocks-big-button-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Big button: block, blockstate, models, loot and recipe files

Write the data of the big button: block.json (id bigbutton, hardness 1.0, stone sound, drops its slot on break), blockstate.json (FOUR_DIRECTIONS, SURFACE; raised and pressed variants), model.json (the raised and pressed boxes from the spec, one texture per side named by base's asset map), item_model.json (the block item), loot_table.json (the block itself), recipe.json (shaped: bb / bb with stone_button, 4 of them, output 1). Textures and the lang key come from base. Done: make contract-check is clean for the data the contract covers.

Size: ~60k tokens.
Covers: bigbutton
Read first: spec bigbutton, For base
Java: BlockBigButton#func_149683_g, BlockBigButton#func_149719_a
Files: mods/openblocks/content/bigbutton/block.json, mods/openblocks/content/bigbutton/blockstate.json, mods/openblocks/content/bigbutton/model.json, mods/openblocks/content/bigbutton/item_model.json, mods/openblocks/content/bigbutton/loot_table.json, mods/openblocks/content/bigbutton/recipe.json

## Comments

### 2026-12-30T04:39:49Z · @content-author

[content-author] partial: Big button data: block with a shape per state, models, item, recipe, loot, one-slot menu
Files: mods/openblocks/content/data/openblocks/horizon/block/bigbutton.json, mods/openblocks/content/assets/openblocks/blockstates/bigbutton.json, mods/openblocks/content/assets/openblocks/items/bigbutton.json, mods/openblocks/content/data/openblocks/recipe/bigbutton.json, mods/openblocks/content/data/openblocks/loot_table/blocks/bigbutton.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/openblocks/horizon/menu/bigbutton.json, mods/openblocks/content/assets/openblocks/models/block/bigbutton.json, mods/openblocks/content/assets/openblocks/models/block/bigbutton_pressed.json, mods/openblocks/content/assets/openblocks/models/item/bigbutton.json
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 8 of 8 passed. From the contract as it is: 4 of 8, the other 4 by timing (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Looked at in the drawn game: the button up on a wall, in the hand and in the slot. The pressed button lies almost in the wall, as in the original.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 10 scenarios pass (rs1, rs3); picture looked at.
