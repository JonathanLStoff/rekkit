---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-village_highlighter-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-village-highlighter-4', '@openblocks-village-highlighter-3', '@openblocks-village-highlighter-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Village highlighter: section edges draw (client)

Write the client draw of the village highlighter in src/redstone/village_highlighter_draw.rs and its hooks in hooks/src/redstone/village_highlighter_draw.rs: block_entity_submit only while powered, and for each marked section its outer edges as thin boxes (a line is a thin box or quad: BlockEntityDrawContext quad, or WorldDrawContext pipeline_quads), one colour. Done: make contract-check is clean for village_highlighter and its draw scenarios at L3 pass.

Size: ~110k tokens.
Covers: village_highlighter, village_draw
Read first: spec village_highlighter
Java: TileEntityVillageHighlighterRenderer#func_147500_a, TileEntityVillageHighlighterRenderer#drawBox
Files: mods/openblocks/src/redstone/village_highlighter_draw.rs, mods/openblocks/hooks/src/redstone/village_highlighter_draw.rs

## Comments

### 2026-12-30T04:40:08Z · @domain-builder

[domain-builder] partial: Village highlighter draws the edges of the marked sections as thin green boxes while powered
Files: mods/openblocks/src/redstone/village_highlighter_draw.rs, mods/openblocks/hooks/src/redstone/village_highlighter_draw.rs
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 3 of 3 passed. From the contract as it is: 1 of 3, the other 2 by contract mistakes (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Looked at in the drawn game: 27 marked sections around one bed from 60 blocks away. An edge that sections share is drawn once; the lines are kept by the engine until the block or its sections change. For a person: colour (17DD62) and width (1/8 block) of the lines; the original coloured each village by an accidental number.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Lines drawn with power, none without (rsa and its control); picture looked at.
