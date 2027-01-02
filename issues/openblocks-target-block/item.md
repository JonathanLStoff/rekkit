---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-target-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-target-contract', '@openblocks-target-second']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Target: block, blockstate, models, loot and recipe files

Write the data of the target: block.json (id target, hardness 1.0, light 0.3, rock material), blockstate.json (FOUR_DIRECTIONS; enabled and disabled), model.json (board 16 by 15 by 1 hinged at the bottom, two stands 16 by 1 by 1 at z 7 and -8, texture 64 by 32, one texture per side from base), item_model.json, loot_table.json, recipe.json (shaped: www / www / s s with wool of any colour and c:rods/wooden, output 1). Done: make contract-check is clean for the data the contract covers.

Size: ~60k tokens.
Covers: target
Read first: spec target, For base
Java: ModelTarget#render, ModelTarget#setRotationAngles
Files: mods/openblocks/content/target/block.json, mods/openblocks/content/target/blockstate.json, mods/openblocks/content/target/model.json, mods/openblocks/content/target/item_model.json, mods/openblocks/content/target/loot_table.json, mods/openblocks/content/target/recipe.json

## Comments

### 2026-12-30T04:40:00Z · @content-author

[content-author] partial: Target data: folded and standing models, shape per state, light 4, item, recipe, loot
Files: mods/openblocks/content/data/openblocks/horizon/block/target.json, mods/openblocks/content/assets/openblocks/blockstates/target.json, mods/openblocks/content/assets/openblocks/items/target.json, mods/openblocks/content/data/openblocks/recipe/target.json, mods/openblocks/content/data/openblocks/loot_table/blocks/target.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/models/block/target.json, mods/openblocks/content/assets/openblocks/models/block/target_active.json, mods/openblocks/content/assets/openblocks/models/item/target.json
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 13 of 14 passed; the 14th, the reload picture, compares clouds and chat too. From the contract as it is: 5 of 14, the other 9 by contract mistakes and timing (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Looked at in the drawn game: flat and standing board from the front and the back, in the hand and in the slot. The block has a state `strength` 0 to 15 that nobody sees.

### 2026-12-30T04:40:00Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 16 scenarios pass (rs2, rs3, rs7); picture looked at.
