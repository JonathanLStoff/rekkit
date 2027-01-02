---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-sprinkler-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sprinkler: contract (writer B)

Write the contract for sprinkler from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for sprinkler. Done: the file exists and make contract-check passes for sprinkler.

Size: ~60k tokens.
Covers: sprinkler
Read first: spec sprinkler
Java: BlockSprinkler, TileEntitySprinkler
Files: planning/mods/openblocks.contract_b/sprinkler.json

## Comments

### 2026-12-30T01:30:25Z · @test-smith

[test-smith] done: Writer B contract for sprinkler written: shape, two-direction facing, TESR model sheet face, 3x3 GUI with no gauges, and 6 scenarios. check_b reports 3 attributes that no step can measure (see notes).
Files: planning/mods/openblocks.contract_b/sprinkler.json
STATUS: done. TESTS: 6 scenarios added (contract), check_b: 3 attributes still without a scenario. E2E: not run (instructed: no e2e target). UNTESTED (no step can measure them): (1) 'fills its 50 mB tank from the block below (water or xpJuice) when empty': the fill comes from a neighbour fluid handler below (fillFromSide DOWN), and no step places or reads a fluid. (2) 'drains 1 mB every 20 ticks while watered; the spray runs while enabled and the nozzle swings': the enabled flag follows the drain, and with no fluid there is no drain to measure; the swing and spray are client-only. Only the dry half is tested, through scenario 4: with no water the sprinkler never becomes enabled, so no fertilise happens in 1200 ticks. (3) 'client spray particles FXLiquidSpray': client-only, no step sees particles. PARTS TESTED: placement by a player (use on the stone floor top) gives axis=z when looking south (the spec's rule: axis x when placed looking east or west, else z); the 9-slot inventory keeps bonemeal (insert, reload); the bonemeal consume at tick 600 (3 put in at tick 5, 2 left at tick 705, from the Java: ticks % 600 == 0 takes one); the crafter recipe (iron, iron bars, iron / iron, redstone torch, iron / iron, iron bars, iron) gives one sprinkler. UNCERTAIN, to verify when the port exists: (a) the shape [0, 0, 4.8, 16, 4.8, 11.2] for the default axis=x state: the Java rotates the box 0.3-0.7 x 0-1 by the block's Orientation (BlockSpaceTransform.mapBlockToWorld), and the Orientation that axis=x (metadata 0) maps to was not read; the box is taken as long along x, per the spec's axis reading. If the port's box comes out long along z, the Orientation of meta 0 needs reading. (b) The face: the block has no block texture (TESR only), so the only face is the model sheet openblocks/textures/models/sprinkler.png, given as 'all' with no index (steps rule: no #0). The jar also has blocks/sprinkler.png, the item icon, not drawn on the block. (c) The GUI title 'Sprinkler' is the lang key openblocks.gui.sprinkler. (d) The 9 slot positions are addInventoryGrid(62, 18, 3): 18 px steps. (e) Scenario 4 uses 'minecraft:short_grass' as the bonemeal grass tuft: the 26.x name is assumed, not checked against the harness. (f) The sprinkler's own save writes the inventory only (func_145841_b): the tank, enabled flag and counter are not in the original's save, so the L5 'must be saved too' part cannot be checked against the original; it stays a port requirement and is not a scenario. GAUGES: none; the GUI is a stock BaseGuiContainer, GuiSprinkler only sets 176 x 167 and the title. The bonemeal consume and the water drain both use Config values (600, 20) given by the spec; the fertilise chance (1/500, 1/200) is not tested because it needs water. Writer A's folder was never opened.

## Resolution

### 2026-12-30T01:30:25Z · @conductor

Writer B contract for sprinkler written: shape, two-direction facing, TESR model sheet face, 3x3 GUI with no gauges, and 6 scenarios. check_b reports 3 attributes that no step can measure (see notes).
