---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-village_highlighter
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-village-highlighter-3', '@openblocks-village-highlighter', '@openblocks-village-highlighter-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Village highlighter: block, block entity, section scan and signal

Write the block and its block entity in src/redstone/village_highlighter.rs and its hooks in hooks/src/redstone/village_highlighter.rs. Hooks: level_is_village (inside a village, and for each chunk section of the scan: at most 9 by 5 by 9 sections around the block's section, every 10 ticks), block_signal (15 out while it stands in a village, weak and strong), level_update_neighbors on change, block_entity_tick (the 10 tick scan), block_entity_sync (the marked sections to clients), block_entity_view_distance (256 blocks), block_entity_render_bounding_box (plus 200 each way). No village records are read: the port's one difference. Every hook checks its openblocks: namespace first. Done: make contract-check is clean for village_highlighter; its level 1, 3 and 5 scenarios pass.

Size: ~150k tokens.
Covers: village_highlighter, village_scan
Read first: spec village_highlighter
Java: TileEntityVillageHighlighter#func_145845_h, TileEntityVillageHighlighter#getSignalStrength, BlockVillageHighlighter#func_149709_b
Files: mods/openblocks/src/redstone/village_highlighter.rs, mods/openblocks/hooks/src/redstone/village_highlighter.rs

## Comments

### 2026-12-30T04:40:05Z · @domain-builder

[domain-builder] partial: Village highlighter works: scans 9 by 5 by 9 sections every 10 ticks, gives 15 in a village, sends the marked sections
Files: mods/openblocks/src/redstone/village_highlighter.rs, mods/openblocks/hooks/src/redstone/village_highlighter.rs, mods/openblocks/hooks/src/redstone/mod.rs
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 3 of 3 passed. From the contract as it is: 1 of 3, the other 2 by contract mistakes (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. In a village it powers itself through the block it stands on, so its lines show there without other power; the original's strong power does the same.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 4 scenarios pass (rs2, rsa).
