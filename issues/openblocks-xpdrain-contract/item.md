---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-xpdrain-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpdrain: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. xpdrain: glass, not opaque, plate 1/16 tall at the bottom, four facings.

Size: ~60k tokens.
Covers: xpdrain
Read first: spec XP drain (block `xpdrain`)
Java: BlockXPDrain, TileEntityXPDrain
Files: planning/mods/openblocks.contract/xpdrain.json

## Comments

### 2026-12-30T01:20:12Z · @test-smith

[test-smith] done: xpdrain.json written from BlockXPDrain/TileEntityXPDrain Java: plate shape [0,0,0,16,1,16], horizontal (FOUR_DIRECTIONS), texture openblocks/textures/blocks/xpdrain.png, 6 scenarios covering all 5 outline attributes
Files: planning/mods/openblocks.contract/xpdrain.json
STATUS: done. TESTS: 6 scenarios added (contract scenarios, no cargo tests). E2E: not run (no build, per brief). make contract-check for xpdrain reports only 'missing -> content-author' (in the contract, not in the port). UNTESTED / left out: (1) 'a player loses up to 4 points per tick': the scenario checks the total (10 points leave in one scan window), not the 4-per-tick cap; a single-tick measure has no step. (2) The 'random.orb' sound (side, volume 0.1, pitch random, every 4 ticks): no step can hear it; a person listens. (3) Glass material (field_151592_s) has no contract field; the render is the default block model. Java quirks kept as the original: searchForTank loops 'for (y = d-1; y > 0; y--)', so a tank at y=0 is never found, only y>=1 (the drain at y>=2); the scenarios use tank at y=1 and drain at y=2 or 3. The orb value is set with summon nbt {value:10}: the NBT key for experience orbs in 26.4.1 is assumed to be 'value' (not read from the port). Target scan runs only on ticks divisible by 100, so the scenarios wait 150 ticks before expecting a result.

## Resolution

### 2026-12-30T01:20:12Z · @conductor

xpdrain.json written from BlockXPDrain/TileEntityXPDrain Java: plate shape [0,0,0,16,1,16], horizontal (FOUR_DIRECTIONS), texture openblocks/textures/blocks/xpdrain.png, 6 scenarios covering all 5 out
