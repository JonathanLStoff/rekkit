---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-xpshower-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpshower: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. xpshower: TESR only, not opaque, pipe box 7..9 pixels, four facings, 1000 mB buffer.

Size: ~60k tokens.
Covers: xpshower
Read first: spec XP shower (block `xpshower`)
Java: BlockXPShower, TileEntityXPShower, ModelXPShower
Files: planning/mods/openblocks.contract_b/xpshower.json

## Comments

### 2026-12-30T01:26:04Z · @test-smith

[test-smith] done: xpshower contract written by writer B: 7 scenarios over all 7 outlined attributes; py -3 target/fleet/check_b.py xpshower passes (only 'in the contract, not in the port' remains).
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/xpshower.json
TESTS/E2E: no code exists, nothing built or run. Shape [7,7,0,9,9,9], facing horizontal, all-face texture openblocks/textures/models/xpshower.png (TESR only, no block model), gui null, energy null, from the Java of BlockXPShower, TileEntityXPShower and ModelXPShower. Orb split numbers (7,3,1,1 for 12; 4 orbs for 50; 7 orbs for 75 in a 1000 cap) use the vanilla EntityXPOrb split (not in this decompile): assumes the port does not merge orbs in one cell. ASSUMED NAMES a builder must confirm: tank block id openblocks:tank; the buffer's NBT as Forge FluidTank writes it at root (FluidName, Amount, Empty when empty); fluid name xpjuice; step argument shapes for expect_data [x,y,z,regex] and expect_entity with radius. UNTESTED: 'a liquid spray of xp juice shows' is client-only (no step reads particles); its covers entry rests on the spawn cycle that turns the spray on (scenario 'the spray's cycle'), the spray itself is a person's check (named in use). 'any fluid handler' (of the attribute 'needs a tank (or any fluid handler)') is only tested with the tank block; another handler is not tested. 'every 3 ticks' is tested as one cycle per 3-tick wait (7 ticks, the orb count shows the cycles), not the phase. Xp rate: 20 mB per point comes from Config.xpToLiquidRatio (default not read; the brief says 20). Writer A's folder was not opened or searched.

## Resolution

### 2026-12-30T01:26:04Z · @conductor

xpshower contract written by writer B: 7 scenarios over all 7 outlined attributes; py -3 target/fleet/check_b.py xpshower passes (only 'in the contract, not in the port' remains).
