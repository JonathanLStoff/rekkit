---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-vacuumhopper-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: vacuumhopper: contract (writer A)

Write the contract for vacuumhopper from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for vacuumhopper. Done: the file exists and make contract-check passes for vacuumhopper.

Size: ~60k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: BlockVacuumHopper, TileEntityVacuumHopper
Files: planning/mods/openblocks.contract/vacuumhopper.json

## Comments

### 2026-12-30T01:12:26Z · @test-smith

[test-smith] done: vacuumhopper contract written from BlockVacuumHopper, TileEntityVacuumHopper, GuiVacuumHopper, ContainerVacuumHopper and the OpenMods helpers: shape, facing none, texture, 10-slot GUI, tank gauge, 13 scenarios. contract-check reports only 'in the contract, not in the port' plus two attributes no step can measure (model valves, portal particle).
Files: planning/mods/openblocks.contract/vacuumhopper.json
TESTS: 0 cargo tests (contract only). E2E: not run (no code, per brief). FIELDS: shape [4,4,4,12,12,12] = setBlockBounds 0.25..0.75 (collision 0.01..0.99 is in java text); facing none (no onBlockPlacedBy); faces all = openblocks/textures/models/vacuumhopper.png (TESR, no block model); gui 176x151, 10 slots at (44,20) grid of 5 (addInventoryGrid, 18 px steps: rows y 20 and 38, x 44..116; no slot restrictions, isInvNameLocalized true only); gauge tank at (140,18) 17x37 grow up shows fluid full 1700 (no 'from': a fluid bar has no texture rectangle); energy null. Tank: getExperienceForLevel(5) = 5*17 = 85 points (OpenModsLib EnchantmentUtils), xpToLiquidRatio = points * Config.xpToLiquidRatio, so 1700 mB only if the config keeps 20 (not checked here). SCENARIOS: placement (L1); item pull from 2 blocks and not pull from 5 blocks (L4); 20-point orb 400 mB (L4); 100-point orb tank 1700 at L3 and the partial orb at L4; collision-top rest via ctl data get entity (L3); sneak-click disable and re-enable (L3 x2); right click opens the 10-slot screen (L3); item output via itemOutputs byte 32 (EAST, ForgeDirection ordinal 5) into a chest (L4); saved data check (L3) and reload_chunk persistence (L5). ASSUMED FORMATS to confirm when the harness runs them: expect_data [x,y,z,regex] with the original NBT names (tank 'Amount', itemOutputs, xpOutputs, vacuumDisabled as byte or boolean); expect_entity radius; ctl command summon with {x}.5 offsets and 'at'; data merge of a byte on the block; 'data get entity' reply matching '0\.9\d'; ctl menu 'slots'. UNTESTED (no step can measure): model draws body and valves per side set (TESR drawn in code; only a pixel or visual check); client portal particle each tick (no step reads particles); pull strength (1-d/15)^2 x (0.05, 0.2) numbers (only the box and the 1.1 collect distance are measured); XP distribution of 50 mB to XP faces and the XP side set (needs a neighbour tank and an XP face, default sides empty); GUI side selector clicks and the tank bar reading (no step clicks a component; sides are set by data merge instead); the 'not opaque', 'rock material' and 'placeable on any side' parts (no step reads material or opacity; setblock only). Creative tab: none for this block (not an item). DECISION CONFLICT: the Java (TileEntityVacuumHopper:224-230) removes the XP orb even when the tank takes only part; the outline's text and the spec's hazard say the orb keeps the points that did not fit ('decided'). I wrote the scenario to the decided behaviour (orb stays with 15 points) and flagged it below. The Java lines for the rest were read; openblocks.groups.md was not read in full (grep for 'orb' found nothing there), so the decision reference 'Open questions' was not checked.

## Resolution

### 2026-12-30T01:12:26Z · @conductor

vacuumhopper contract written from BlockVacuumHopper, TileEntityVacuumHopper, GuiVacuumHopper, ContainerVacuumHopper and the OpenMods helpers: shape, facing none, texture, 10-slot GUI, tank gauge, 13
