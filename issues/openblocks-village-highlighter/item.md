---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-village_highlighter-contract
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Village highlighter: contract from the Java

Write the contract for village_highlighter: FOUR_DIRECTIONS, the 15 signal while the block stands in a village (level_is_village at its position), the 10 tick scan of at most 9 by 5 by 9 chunk sections and its sync, the neighbour update on change, the powered-only draw of section edges, the 256 block view distance. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for village_highlighter.

Size: ~40k tokens.
Covers: village_highlighter
Read first: spec village_highlighter
Java: BlockVillageHighlighter#func_149709_b, TileEntityVillageHighlighter#func_145845_h, TileEntityVillageHighlighter#getSignalStrength
Files: planning/mods/openblocks.contract/village_highlighter.json

## Comments

### 2026-12-30T00:46:47Z · @test-smith

[test-smith] partial: village_highlighter contract written from the Java: full-cube shape (no setBlockBounds), FOUR_DIRECTIONS facing horizontal, model texture village.png, gui and energy null, 4 scenarios (placement level 1; no signal outside a village; 15 on a wire inside a village at level 3; wire powered through it at level 4). make contract-check shows no scenario problems for it; the remaining lines are content-author stage (no port yet).
Files: planning/mods/openblocks.contract/village_highlighter.json
TESTS: 4 scenarios added; no cargo tests or e2e (test-writer mode: no mod code, so nothing to build; mods/openblocks/tests does not exist yet). E2E: not run. The Java's signal is canVillagersBreed (TileEntityVillageHighlighter.java:80-91 and 93-95): 15 only while a village that contains the block has fewer villagers than int(doors*0.35); the contract writes that rule in the java text, and the scenario that expects 15 assumes the village placed is breedable (a fresh village may not be; the builder/harness should confirm). UNTESTED: (1) the 10-tick scan and marked sections (no step reads the marks; the port's marks are visible only in the render or through a ctl the builder would have to expose); (2) L3 render edges while powered, one colour (client render only, no step reads it); (3) L5 sync every 10 ticks and the 256-block view distance (TileEntity func_145833_n = 65536.0; no step reads the render distance); (4) strong 15 separately from weak (a lamp reacts to any power, so it does not prove 15); (5) comparator and door beside it (only the wire is tested). Unverified guesses to confirm when the harness runs: the structure id minecraft:village_plains and its placement at [-2,0,-2] (the plot's corner, so the block at [0,1,0] is inside the village's extent). Also: whether the highlighter emits redstone to neighbours at all depends on the vanilla Block.canProvidePower default, which is not in the decompiled tree (the OpenBlock base has no override); the Java defines the weak and strong power methods only. Scratch dir: target/fleet/scratch/openblocks-village-highlighter (created via progress only). I did not open or search the other contract folder.

## Resolution

### 2026-12-30T00:47:19Z · @conductor

The file is written, contract-check names no scenario problem; what a step cannot read is in its notes, the rest goes to the settle ticket.
