---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-xpshower-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpshower: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. xpshower: TESR only, not opaque, pipe box 7..9 pixels, four facings, 1000 mB buffer.

Size: ~60k tokens.
Covers: xpshower
Read first: spec XP shower (block `xpshower`)
Java: BlockXPShower, TileEntityXPShower, ModelXPShower
Files: planning/mods/openblocks.contract/xpshower.json

## Comments

### 2026-12-30T01:31:51Z · @test-smith

[test-smith] done: xpshower contract written (writer A): shape [7,7,0,9,9,9], TESR-only texture, gui and energy null, 8 scenarios covering all 7 outlined attributes; make contract-check gives only the normal 'in the contract, not in the port' line for xpshower.
Files: planning/mods/openblocks.contract/xpshower.json
TESTS/ROLE FIELDS: scenarios 8 (levels 1, 1, 3, 4, 4, 3, 5, 4). E2E: not run (no build, per brief). UNTESTED: none by the steps, except the client spray: 'a liquid spray of xp juice shows while it spawns orbs' is covered by the orb-spawn cycle scenario (the scenario name says a person checks the spray). Sound: none in the shower's Java. Writer A did not open openblocks.contract_b. Facts used: Java BlockXPShower#func_149719_a / setBoundsBasedOnOrientation (0.4375..0.5625 in x and y, 0..0.5625 in z, rotated by orientation), func_149662_c (not opaque), TileEntityXPShower#trySpawnXpOrbs (fillFromSide 50 from orientation north(), xp = buffer/20 via LiquidXpUtils, orbs at x+0.5, y, z+0.5 as EntityXPOrbNoFly, sync every tick), #updateState (isOn = not indirectly powered), #onAdded and #onNeighbourChanged (updateState), ModelXPShower ctor (main 2x1x9 and end 2x1x2 on 32x32). Fill is the whole free space (1000 mB) per cycle, so one 3-tick cycle takes 1000 mB and spawns 50 xp; the scenarios use 'tick freeze' and 'tick step 3 / 9' to count cycles exactly. Shared setup: the tank and xpbucket steps follow planning/mods/openblocks.contract/tank.json (openblocks:xpbucket, 1000 mB a bucket, 'Amount' in expect_data). Positions: the orb and drain scenarios run at x=10, 15 and 20 with area [30, 6] so that orbs left by one scenario are out of radius for the next. Facing rule used: a block placed by a player from the north has facing=north and its wall at the south; the wall is opposite the facing (scenario with facing=east takes from the west tank). The buffer rests at 0 mB (each cycle drains it below 20 mB, so reload scenario checks the tank and the shower still running instead of a non-zero buffer; the original cannot hold a non-zero buffer at rest). Fluid name is not written anywhere: the tank is filled by the bucket, so no fluid id is needed. Fields 'java' and 'faces' use the TESR texture openblocks/textures/models/xpshower.png (no face_alpha: the TESR's blend was not read; no colour pass was checked).

## Resolution

### 2026-12-30T01:31:51Z · @conductor

xpshower contract written (writer A): shape [7,7,0,9,9,9], TESR-only texture, gui and energy null, 8 scenarios covering all 7 outlined attributes; make contract-check gives only the normal 'in the con
