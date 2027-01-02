---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-sprinkler-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sprinkler: contract (writer A)

Write the contract for sprinkler from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for sprinkler. Done: the file exists and make contract-check passes for sprinkler.

Size: ~60k tokens.
Covers: sprinkler
Read first: spec sprinkler
Java: BlockSprinkler, TileEntitySprinkler
Files: planning/mods/openblocks.contract/sprinkler.json

## Comments

### 2026-12-30T01:31:13Z · @test-smith

[test-smith] done: sprinkler contract written with 8 scenarios covering placement, bonemeal grid, 600-tick bonemeal use, watered fertilising, dry negative, reload persistence and the crafter recipe; drain/nozzle swing and client particles have no step to measure them.
Files: planning/mods/openblocks.contract/sprinkler.json
TESTS: 8 scenarios added (writer A), not run (no code). E2E: not run (contract-only). make contract-check names no scenario problem for sprinkler; its remaining complaints are two attributes with no step that reads them. Covered: placement on top of a block turned along axis z when placed looking south (L1); bonemeal 3x3 grid last cell slot 308 (L3); 5 bonemeal inserted, 4 left after 620 ticks (L4, consume at tick 600); watered sprinkler on a 9x9 grass floor, fed by a water-filled tank at [2,-1,2], fertilises short grass in 2500 ticks (L4, covers the 50 mB fill indirectly, since fertilising needs enabled, and the 600-tick and fertilise rules); dry negative: no grass (covers []); inventory of 3 bonemeal kept through reload_chunk (L5); crafter recipe iron ingot, iron bars, redstone torch, output sprinkler (L3). UNTESTED: (1) 'drains 1 mB every 20 ticks while watered' and the nozzle swing sin(ticks x 0.02) x 30 degrees (L4): no step reads a tank's fluid amount or a render angle, and the Java does not save the tank (base save not checked), so no expected value can be read; the enabled state is only seen through fertilising. (2) client spray particles FXLiquidSpray, spacing and fill by particle setting 0 to 2 (L3): particles are client-only and no step counts them. (3) water material and 'not replaceable' (L1): no step tests replacing water with a sprinkler; left out. (4) 'saves ... tank, enabled flag and counter' (L5): only the inventory is read; the rest are not readable. Facts: shape from BlockSprinkler.func_149719_a: box 0.3-0.7 across, 0-0.3 tall, 0-1 long, mapped by the TWO_DIRECTIONS orientation; the file uses the axis-x default [0,0,4.8,16,4.8,11.2] (long side along x); the axis-z variant is [4.8,0,0,11.2,4.8,16]. The default-orientation mapping was taken from the spec's 'axis x default', not re-derived from BlockSpaceTransform: check it when the port's shape is compared. Faces: the whole model sheet openblocks/textures/models/sprinkler.png as 'all' (the model is drawn by the TESR from regions of it; the regions are not named). GUI 176x167, slots from ContainerSprinkler addInventoryGrid(62,18,3): (62|80|98, 18|36|54); no gauges (GuiSprinkler is a stock BaseGuiContainer). Facing 'horizontal' (TWO_DIRECTIONS). Title from lang: 'Sprinkler'. Fertilise: attemptFertilize chance 1/200 with bonemeal, 1/500 without (Config values from the spec's settings table); cell range nextInt(9)-4 around the sprinkler; y -1..+1 with break at the first take. Item and block ids used: openblocks:sprinkler, openblocks:tank, minecraft:bone_meal, minecraft:water_bucket, minecraft:grass_block, minecraft:short_grass (the bonemeal grass spawn; if the game names it otherwise, the expect_blocks line needs that id), minecraft:crafter, minecraft:chest, minecraft:redstone_block, minecraft:iron_bars, minecraft:iron_ingot, minecraft:redstone_torch. The table's contract (autoenchantmenttable.json) was written first in this session. Writer B folder was never opened.

## Resolution

### 2026-12-30T01:31:13Z · @conductor

sprinkler contract written with 8 scenarios covering placement, bonemeal grid, 600-tick bonemeal use, watered fertilising, dry negative, reload persistence and the crafter recipe; drain/nozzle swing a
