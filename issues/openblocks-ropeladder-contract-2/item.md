---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-ropeladder-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ropeladder: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: ropeladder
Read first: spec ropeladder
Files: planning/mods/openblocks.contract_b/ropeladder.json

## Comments

### 2026-12-30T00:38:37Z · @test-smith

[test-smith] partial: Contract file for ropeladder written from BlockRopeLadder, the spec's render numbers (flat quad 1/64, slab 1/16; BlockRopeLadderRenderer not opened), OpenModsLib Orientation and BlockRotationMode.FOUR_DIRECTIONS; 7 scenarios; 4 attribute texts covered by 3 scenarios, the rest blocked as listed.
Files: planning/mods/openblocks.contract_b/ropeladder.json
TESTS: 7 scenarios in ropeladder.json; 3 of them carry covers (climb from every side, neighbour break, chain break), which name 4 attribute texts; the placement, column, collision and hardness scenarios have covers []. E2E: not run (test-writer mode). make contract-check MOD=openblocks OWNER=test-smith: the ropeladder file is not named in its output; the run now reports 8 problems in other blocks (devnull, target) in the same owner scope, which are not this file and were not opened. Java facts used: hardness 0.4; step sound ladder; not opaque; renderIdFlat; isLadder always true; drop 1 unless Config.infiniteLadder; neighbour update removes when the cell in front (north of the orientation) is air and the block above is not this block; breakBlock removes the block below while its y (after --y) is > 0, so a chain goes down to y 1 only; afterBlockPlaced places down the column while y > 0, the cell is air and (not infinite) the stack holds more than 1, so placing N ropes at y 2 next to a wall gives one rope at y 1 and leaves N-2 items. Shape: the default meta 0 is XP_YP; its north() is NORTH (-z) from the Orientation constructor (local SOUTH maps to z.dir); the quad and the slab sit on the north face of the cell, so the outline is [0,0,0,16,16,0.25] (selection 1/64) and collision is 1 px thick on the same face. Placement from a surface: SOUTH clicked gives XP_YP (rope faces the wall to the north), EAST gives ZN_YP (north() = WEST, verified by the same mapping), NORTH gives XN_YP, WEST gives ZP_YP, UP and DOWN give null. Collision for living entities is by BlockUtils.get2dOrientation == orientation.north(). Texture: the block's side-0 icon, assumed to be assets/openblocks/textures/blocks/ropeladder.png#0 (the renderer was not opened). The sprite path form is unconfirmed by the check. Covered attributes: 'climbable from every side (isLadder always true)' and its is_ladder twin (scenario 'rope ladder climbs from every side', north, south, east and west walls, open-ended measure at 0.2 s); 'neighbour update breaks it when the cell in front is air and the block above is not a rope' (scenario 'rope ladder breaks when the wall in front of it is removed'; the 'block above is a rope stays' half is not tested); 'breaking drops the rope below as well, down the chain (depth capped)' (scenario 'breaking the top rope ladder drops the rope below it too'; the depth cap is not a number in the Java, see follow-ups). UNTESTED (blockers): 'placeable on a surface in four directions' (only the south-face placement is in a scenario); 'flat double-sided quad render, 1/64 thick, on the facing side (not a cube)' (the outline check covers thickness, the double-sided render is not measured); 'collision slab 1/16 thick: a living entity collides only from its facing side; non-living always' (the living case is in a scenario with covers [], the pass-through case and the non-living case are not); 'placing on a surface places more ropeladders down the column, one item each unless infinite mode' and its 'stops at the world bottom and at the depth bound' twin (the non-infinite column is in a scenario with covers []; the infinite half needs a config setter); 'drops 1 item, 0 in infinite mode' (infinite half needs a config setter). Not stated as attributes but in the Java: not opaque and ladder sound have no host read (see the ladder report).

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
