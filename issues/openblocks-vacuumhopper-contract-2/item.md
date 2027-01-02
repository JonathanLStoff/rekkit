---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-vacuumhopper-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: vacuumhopper: contract (writer B)

Write the contract for vacuumhopper from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for vacuumhopper. Done: the file exists and make contract-check passes for vacuumhopper.

Size: ~60k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: BlockVacuumHopper, TileEntityVacuumHopper
Files: planning/mods/openblocks.contract_b/vacuumhopper.json

## Comments

### 2026-12-30T01:11:48Z · @test-smith

[test-smith] done: Wrote contract_b/vacuumhopper.json: shape, GUI (10 slots, 176x151, tank gauge), 8 scenarios covering placement, pull and collect, the 3-block box, XP at 20 mB per point, the 1700 mB cap, the partial orb, the sneak toggle, the GUI open and the save/reload. Four attributes have no step that can measure them, so check_b still lists them.
Files: planning/mods/openblocks.contract_b/vacuumhopper.json
UNTESTED (no step can measure it): (1) L3 'collision cube 0.01 to 0.99, selection cube 0.25 to 0.75': the selection box is the contract shape [4,4,4,12,12,12] from the constructor; the collision cube has no step that reads it, and items land in the 1.1 collect zone before they rest on it. (2) L4 'every 10 ticks distributes 50 mB ... moves one inventory slot to one item face': the output needs the side sets toggled in the GUI's side selector and no step clicks a selector; the default set is not set in the constructor. (3) L3 'model draws body and valves per side set': a visual TESR check, no photo step compares valve per side set. (4) L3 'client portal particle': particles are not visible to any step. Other notes: the faces entry 'all' is the model texture file (the body is drawn by the TESR, no sheet index); the gauge 'from' is null because the tank bar is a GuiComponentTankLevel that draws a fluid icon, not a drawTexturedModalRect. The GUI slots are the 5-wide grid from addInventoryGrid(44, 20, 5) in row order at 18 px steps (not verified in the container's code beyond the call). Summon NBT keys ('value' for an XP orb, 'Item' for an item) and the tank NBT key ('Amount' via a loose regex on data get block) are guesses for the builder to match: the builder names the save. The recipe (shapeless hopper + obsidian + ender eye, Config 459-461) is not a scenario: no outline attribute names it. The save attribute is outlined as L3 and has a level-3 scenario; the reload is a separate level-5 scenario (its covers are empty). The outline's L3 level is kept, not changed.

## Resolution

### 2026-12-30T01:11:48Z · @conductor

Wrote contract_b/vacuumhopper.json: shape, GUI (10 slots, 176x151, tank gauge), 8 scenarios covering placement, pull and collect, the 3-block box, XP at 20 mB per point, the 1700 mB cap, the partial o
