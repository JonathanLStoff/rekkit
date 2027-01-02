---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-squeegee-stencil-drawingtable-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: squeegee / stencil / drawing table: contract (writer B)

Write one contract file per name from the Java, independently: shape, facing (drawing table: four directions), face sprites (drawing table: top and front, the others the default icon), GUI slots (drawing table: one slot at 80, 34), sprite, stack size, hardness, and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: squeegee, stencil, drawingtable
Read first: spec squeegee, stencil, drawingtable
Files: planning/mods/openblocks.contract_b/squeegee.json, planning/mods/openblocks.contract_b/stencil.json, planning/mods/openblocks.contract_b/drawingtable.json

## Comments

### 2026-12-30T02:01:48Z · @test-smith

[test-smith] done: Writer B contract files for squeegee (6 scenarios), stencil (6) and drawingtable (12) written from the Java; check_b passes for all three (only the normal 'in the contract, not in the port' lines); check_steps prints no problems for my files.
Files: planning/mods/openblocks.contract_b/squeegee.json, planning/mods/openblocks.contract_b/stencil.json, planning/mods/openblocks.contract_b/drawingtable.json
TESTS: 24 scenarios added (squeegee 6, stencil 6, drawingtable 12); pass/fail not run: no game, no e2e, per the brief. E2E: dry-run not run (brief says build nothing, run no e2e target). Java decisions: squeegee max_stack is 1 (ItemSqueegee constructor calls setMaxStackSize(1)), not the 64 in the outline and spec; stencil max_stack 64 (never set); drawing table faces top drawingtable_top, front (south, the side turned to the placer) drawingtable_front, side drawingtable (the block default icon, OpenBlock base; not verified in OpenBlock itself). Stencil sprite is the 15 blocks/stencilcover_<name>.png files in ordinal order (Stencil enum ordinal 0 is CREEPER_FACE, so the sub-type 0 cover is stencilcover_creeperface, not stencilcover_full). The names file had no entry for these classes (grep for Stencil/DrawingTable/Squeegee found nothing), so every name was read from the Java listings with java-show; none guessed. Canvas data for the scenarios uses the original's field names: baseColors (int array, index 0 down, 1 up, 2 north, 3 south, 4 west, 5 east) and stencilsNorth etc. with layers layer_N {color, rotation, stencil as the enum NAME string, hasStencilCover} (SyncableBlockLayers.getNBT). Assumptions a builder should verify: (1) the harness's use/interact on a block clicks the face toward the player (north for a player at z -1.5), so squeegee/stencil use on [0,1,0] or [1,1,0] hits the north side; (2) the item of a `use` with keep:true is the stack the harness holds after a shift-click from the table's slot 300; (3) the ctl inventory reply shows each stack's count as `count` (squeegee 'two stacks of one' scenario); (4) the reply of `execute if entity` is 'Test passed' or 'count: N' (drop scenarios); (5) the photo scenario in stencil.json uses a guessed hotbar region [0.3,0.88,0.7,1.0] and min_changed 40, to be tuned by whoever runs it. The canvas block id is openblocks:canvas (outline id canvas). NOT TESTABLE by any step (named, not faked): squeegee sound openblocks:squeegee.use (name, volume 1.0, pitch 1.0 in the use text; a person listens); squeegee 'no metadata' (no step reads it); squeegee sponge-or-slime branch (sponge is vanilla, so the slime branch is unreachable); stencil creative tab and the list of 15 stacks (no step reads the creative menu); stencil icon out of range (needs a pattern index past 14, unreachable by play; left out, the bounds check is a crash fix), stencil icon only partly tested by the hotbar photo scenario (the cover texture itself is checked by contract-check's sprite list); stencilLoot (off by default; repeated chest loot is not a step); stencil 'not crafted' (no recipe, not a step); drawing table wood material (no step reads a material), top and front texture pixels (contract-check's faces compare; the scenarios check placement and facing), the preview sprite's enabled state (visual only). A `check_steps` count line (43 for the three names together) includes scenarios of other names in the same run; my own files total 24. check_b's message for the stencil icon attribute names a path in the other writer's folder; I did not open or search that folder.

## Resolution

### 2026-12-30T02:01:48Z · @conductor

Writer B contract files for squeegee (6 scenarios), stencil (6) and drawingtable (12) written from the Java; check_b passes for all three (only the normal 'in the contract, not in the port' lines); ch
