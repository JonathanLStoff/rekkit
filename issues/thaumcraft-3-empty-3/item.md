---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-hole
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-empty', '@thaumcraft-3-empty-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Empty space: content

An invisible, unbreakable block with no collision, no item, no drop and no creative tab entry. Done: make contract-check is clean for empty_space and its level 1 scenario passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Covers: empty_space
Read first: spec Empty Space block entity
Java: BlockHole:11-68
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/empty_space.json

## Comments

### 2026-12-28T03:37:21Z · @content-author

[content-author] partial: empty_space content is written (invisible, unbreakable, no collision, light 10, no item, drop or tab entry) and check-mods passes, but contract-check still reports 6 model problems: the contract wants tunnel.png on all six faces of a block that is not drawn as a cube.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/empty_space.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: partial. COUNTS: 1 block, 0 items, 0 recipes, 1 loot table (empty pools), 2 lang keys (block name, tab title). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check: 6 problems for empty_space, 'face <north|east|south|west|up|down>: the model draws nothing there'. The other content-author problems are for blocks and items of other tickets. MISSING: none. The model has no elements on purpose: the ticket says invisible, and a tunnel.png cube would pass the check but fill the opening. After content-gen I deleted the item model (items/empty_space.json) and the creative tab file (its icon and only entry were empty_space), emptied the loot table and replaced the cube model. Scenarios were not run (step 8), including level 1. The outline is the full cube, as the contract asks; the original's selection box is empty (BlockHole#b_:50). random_ticks is left out: BlockHole:19 may set it, but the lines in the brief show no tick method. The particle texture is thaumrust_3:block/empty_space_all.

### 2026-12-28T03:38:43Z · @content-author

[content-author] partial: empty_space content is written (no collision, unbreakable, light 10, no item, drop or tab entry), but contract-check is not clean: 6 'model draws nothing there' findings remain, because the original is drawn by a renderer and the block model is deliberately empty.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/empty_space.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/empty_space.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: partial. COUNTS: blocks 1, items 0, recipes 0, loot tables 1 (empty), lang keys 1. CHECK: make check-mods MOD=thaumrust_3 FAIL, on files outside this ticket: first run creative_tab names thaumrust_3:alumentum, which was not a registered item; last run horizon/entity_type/advanced_clay_golem.json is in a folder the packer refuses. It stops at the first error, so it has not vouched for empty_space. contract-check for empty_space: 6 findings, one per face (north, east, south, west, up, down): 'the model draws nothing there'. MISSING: the tunnel star field. A cube with tunnel.png on each face would probably clear the check, but was not used: it would fill the opening with opaque faces, while TileHoleRenderer draws only where the hole touches solid blocks. The level 1 scenario and the other scenarios were NOT run. The block files were written by the earlier agent on this bead; this run reviewed them against BlockHole. content-gen, run as the brief asks, adds items/empty_space.json and a creative-tab entry for this block; both were removed again by hand, and any later content-gen run will put them back.

### 2026-12-28T03:38:43Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T03:40:46Z · @conductor

Accepted: content is right; its faces are drawn by code, the contract now says so and contract-check is clean for it. The star field is be1-render-starfield.
