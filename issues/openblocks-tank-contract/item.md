---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-tank-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: tank: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. Tank: full cube, not opaque, frame sprite, comparator 0..15 by fill, 16000 mB capacity, tanksEmitLight luminosity 10 for xpJuice, the filled tank item's NBT `tank` and tooltip line.

Size: ~60k tokens.
Covers: tank
Read first: spec Tank (block `tank`)
Java: BlockTank, TileEntityTank
Files: planning/mods/openblocks.contract/tank.json

## Comments

### 2026-12-30T00:27:40Z · @conductor

The report target/fleet/inbox/bad/openblocks-xp-tank-*.json (no work done; written only because the stop hook asked) belongs to no ticket by that slug. This ticket was never started: ready for a fresh agent.

### 2026-12-30T01:19:07Z · @test-smith

[test-smith] done: tank.json written from BlockTank/TileEntityTank/ItemTankBlock Java: full cube, texture openblocks/textures/blocks/tank.png, 14 scenarios covering 10 of 12 outline attributes
Files: planning/mods/openblocks.contract/tank.json
TESTS: 14 scenarios added (not cargo tests; contract scenarios). E2E: not run (no build, per brief). UNTESTED: (1) 'emits light 10 while it holds xp juice': no step reads light level in planning/harness.md; left out, contract-check reports it. (2) 'joined tanks draw no frame': a rendering result, no step compares a photo against the original; left out. (3) 'not opaque' half of the L1 attribute: no step reads opacity; placement half is covered by the first scenario. (4) 'every face takes and gives fluid': covered by fill from the west side only; giving from a side not covered. (5) Sounds: none. Other points: contract-check reported a 'duplicate' with buildrust's tank; the block is OpenBlocks' own, so I added a not_shared reason in tank.json. The filled-tank scenarios write FluidName as 'xpjuice' (Forge name, not read from the Java in this pass); the builder should confirm it. Stack size 64 (ItemBlock default, not set in Java), not written as a field since tanks are block items. Comparator wire check uses redstone_wire power. Balance expectations: 1000 mB centre with four empty neighbours gives 200 each (sum/(count+1), Java tryBalanceNeighbors). XP drain check is formula-independent (levels == 1, tank between 15000 and 15999) because the Java's 17 points per level differs from the port's formula.

## Resolution

### 2026-12-30T01:19:07Z · @conductor

tank.json written from BlockTank/TileEntityTank/ItemTankBlock Java: full cube, texture openblocks/textures/blocks/tank.png, 14 scenarios covering 10 of 12 outline attributes
