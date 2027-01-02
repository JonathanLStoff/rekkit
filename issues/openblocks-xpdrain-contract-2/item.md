---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-xpdrain-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpdrain: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. xpdrain: glass, not opaque, plate 1/16 tall at the bottom, four facings.

Size: ~60k tokens.
Covers: xpdrain
Read first: spec XP drain (block `xpdrain`)
Java: BlockXPDrain, TileEntityXPDrain
Files: planning/mods/openblocks.contract_b/xpdrain.json

## Comments

### 2026-12-30T01:22:12Z · @test-smith

[test-smith] done: xpdrain contract written (writer B): plate shape [0,0,0,16,1,16], horizontal facing (four facings tested), one texture on all faces, 7 scenarios covering all 5 outlined attributes. py -3 target/fleet/check_b.py xpdrain reports no scenario problem.
Files: planning/mods/openblocks.contract_b/xpdrain.json
result: TESTS n/a (contract). E2E: not run (no e2e target by rule). Java used: BlockXPDrain ctor (bounds 0,0,0 to 1,0.0625,1, FOUR_DIRECTIONS, Material glass, func_149662_c false); TileEntityXPDrain.func_145845_h (search on world ticks % 100 == 0, then orbs, then players), searchForTank (scans down from y-1 to y>0; the first non-air block that is an IFluidHandler or has no tile entity is the target; a non-air opaque block without a handler stops the scan), tryDrainPlayer (min(4, XP) points per tick, the tank's accepted amount decides the points taken, rounded down), tryConsumeOrb (the orb is removed only when the whole 20 x value is accepted). Texture: assets/openblocks/textures/blocks/xpdrain.png (checked in the jar). Facts used by the scenarios: a player whose box meets the drain's cell is drained (getEntitiesWithinAABB intersects), so 'tp' into the cell counts. The 'glass' material of the ticket is not measurable by any step: no step reads the material; not_opaque comes from func_149662_c false, and the shape is covered by the shape field. UNTESTED: the material (glass) and the registry texture's exact pixels are checked by the contract's faces only; the 0.3 bottom band of the orb test is tested by one orb inside it (summoned at block y 1, which lands on the plate); an orb above the band is not tested (an orb falls onto the plate, so no step can hold one above it). Assumptions for the builder: the tank NBT root is 'tank' with Amount (same as the tank contract); the tank is filled with a setblock, then 'data merge block' and reload_chunk, because setblock cannot carry NBT; the searchForTank timing: each scenario waits 110 ticks after the drain and tank are placed (one search of world tick % 100 == 0 must occur after placement). Scenario 'xp taken from a player equals the xp juice the tank accepts': a tank 100 mB short of full takes 5 points (4 on the first tick, 1 on the second, the rest rounds to 0): the points lost equal 20 mB times nothing else created, so 5 points for 100 mB; the expectation is exact. Points are measured as 'experience query @s points' within the level, so the player is set to level 30 with 100 points (no level boundary inside the test). The 'abs($a - 800) <= 80' tolerance in the 10-tick drain covers a tick that falls between the two measurements.

## Resolution

### 2026-12-30T01:22:13Z · @conductor

xpdrain contract written (writer B): plate shape [0,0,0,16,1,16], horizontal facing (four facings tested), one texture on all faces, 7 scenarios covering all 5 outlined attributes. py -3 target/fleet/
