---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:xp-tank-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: tank: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots, sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name. Tank: full cube, not opaque, frame sprite, comparator 0..15 by fill, 16000 mB capacity, tanksEmitLight luminosity 10 for xpJuice, the filled tank item's NBT `tank` and tooltip line.

Size: ~60k tokens.
Covers: tank
Read first: spec Tank (block `tank`)
Java: BlockTank, TileEntityTank
Files: planning/mods/openblocks.contract_b/tank.json

## Comments

### 2026-12-30T01:20:09Z · @test-smith

[test-smith] done: tank contract written (writer B): full cube shape, one texture on all faces, 19 scenarios covering 9 of the 12 outlined attributes; the frame, the light level and the sides attribute are named in notes as not measurable by any step. py -3 target/fleet/check_b.py tank reports no scenario problem; one id clash with buildrust remains (see follow_ups).
Files: planning/mods/openblocks.contract_b/tank.json
result: TESTS n/a (contract). E2E: not run (no e2e target by rule). UNTESTED (no step can measure): (1) L1 'joined tanks draw no frame between them': visual; a person looks. The frame is drawn with the same icon as the faces (BlockTankRenderer, one sprite for every edge), so faces.all is the only sprite. (2) L3 'emits light 10 while it holds xp juice': no step reads the light level; luminosity 10 is Fluid.getLuminosity for xpJuice via TileEntityTank.getFluidLightLevel, gated by Config.tanksEmitLight. (3) L6 'every face takes and gives fluid (sides ignored)': no step chooses the clicked face and there is no fluid pipe in the step list; the Java ignores the side in fill and drain (TileEntityTank.fill/drain take a ForgeDirection and never read it). Not covered by any scenario. Also not tested: the item tooltip line '<amount> mB (<percent>%)' (ItemTankBlock.func_77624_a) and the filled name '%s Tank' with 'Liquid XP' (lang tile.openblocks.tank.filled.name, fluid.OpenBlocks.xpjuice); ctl inventory may not show tooltips; the drop test checks the NBT only. ASSUMPTIONS the builder must honour: (a) the tank's NBT root key is 'tank' (SyncableTank named by its field), fields FluidName, Amount, Capacity (FluidTank.writeToNBT); (b) scenarios fill a tank with a setblock then ctl command 'data merge block {x} {y} {z} {tank:{...}}' then reload_chunk, because setblock cannot carry NBT; if the port's block entity does not read merged NBT on load, this is a harness question, not a Java one; (c) the empty-hand XP expectation is a range (140 to 340 mB, i.e. 7 to 17 points): the Java's OpenModsLib EnchantmentUtils.getExperienceForLevel gives 17 points for level 0 to 1 (level x 17), and the spec says the port uses today's curve; the exact number is the port's. The 20 mB per point rule is checked only as a range, since the level-to-points figure is not known to the test. (d) Java numbers used: comparator = max(trunc(15 x ratio), 1) when not empty (BlockTank.func_149736_g); fill of 8000 gives 7, 1000 gives 1, full gives 15. Balance of a full tank with two empty E/W neighbours: suggested = 16000 / 3 = 5333 (tryBalanceNeighbors), tolerance 1 for the rounding of later ticks. Fall: tryFillBottomTank pushes the whole top amount into the tank below (16000). Column drain: drainFromColumn takes the tank above first. Column fill: a bucket on the lower tank fills it first (fillColumn). Empty bucket on a tank: 1000 mB taken only at 1000 or more (the 999 scenario). Survival: a filled bucket used on a tank comes back as an empty bucket (tryEmptyItem, not in creative). The full-tank click is handled and the bucket is kept (qty 0). Stack size: not a contract field for a block; the Java default 64 applies (spec).

## Resolution

### 2026-12-30T01:20:09Z · @conductor

tank contract written (writer B): full cube shape, one texture on all faces, 19 scenarios covering 9 of the 12 outlined attributes; the frame, the light level and the sides attribute are named in note
