---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forustry spec slice: workbenches

## Description

Part mode on the slice workbenches: files in target/fleet/parts/forestry_slices/workbenches.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:25:56Z · @spec-writer

[spec-writer] done: Workbenches slice written: worktable, analyzer, escritoire, the research game, circuit boards and the soldering iron; 16 tickets (1260k).
Files: planning/mods/forestry.parts/workbenches.md, planning/mods/forestry.parts/workbenches.features.json, planning/mods/forestry.tickets/workbenches.json
counts: blocks 3 (worktable, analyzer, escritoire), items 5 (soldering_iron, circuit_board_basic/enhanced/refined/intricate), features 4 (worktable_recipe_memory, escritoire_research_game, circuit_boards, soldering_iron_layouts), entities 0, multiblocks 0, tickets 16 (1260k). Keys of other slices depended on: engines-powered-base, bee_genetics-individual (analyzer), bee_genetics-mutation (escritoire), engines-circuits (circuit boards). Key for the farm slice: workbenches-circuit-boards. Read: all listed classes in the slice file list except as noted. Unread: InventoryEscritoire (slot filters, caller of EscritoireGame.initialize), InventoryAnalyzer slot filters, ItemSolderingIron, ItemInventory base (soldering iron save path), TilePowered, ContainerItemInventory, FluidHelper.drainContainers, SlotCraftMatrix, species getResearchBounty/getResearchSuitability (genetics), CircuitSocketType values. Block shape and facing: not found in the classes read. make fleet-tickets CHECK=1 was run once; its printed list is capped at about 80 lines of 442 problems, none names a workbenches key or file, so the workbench lines are unconfirmed beyond that list. The engine circuit classes, the CircuitId use and the soldering iron item class are outside this slice's files.

## Resolution

### 2026-12-28T07:25:56Z · @conductor

Workbenches slice written: worktable, analyzer, escritoire, the research game, circuit boards and the soldering iron; 16 tickets (1260k).
