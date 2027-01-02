---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec part block_entities

## Description

Part mode for target/fleet/parts/thaumrust_3/block_entities.txt: outline planning/mods/thaumrust_3.parts/block_entities.md, attributes planning/mods/thaumrust_3.parts/block_entities.features.json, tickets planning/mods/thaumrust_3.tickets/block_entities.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:34:43Z · @spec-writer

[spec-writer] done: Block entities part of thaumrust_3 specified: 15 block entities, 15 GUI classes, 17 renderers, 105 attributes on 20 blocks, 66 tickets; this part's lines pass the ticket check.
Files: planning/mods/thaumrust_3.parts/block_entities.md, planning/mods/thaumrust_3.parts/block_entities.features.json, planning/mods/thaumrust_3.tickets/block_entities.json
STATUS: done
SPEC: planning/mods/thaumrust_3.parts/block_entities.md
TICKETS: 66 tickets, 7400k tokens (18 contract, 5 texture, 10 content, 33 code); none names a key in another part (those keys do not exist yet, see follow_ups)
COUNTS (registered in the Java / outlined): block entities 24 registered in all, 15 in this part's list / 15 outlined (TileJar is a base class; the other 9 are block_entities2's: InfusionWorkbench, Lifter, Marker, Mirror, Nitor, Owned, ResearchTable, Sensor, Table); GUI classes 15 / 15 (14 screens and 1 popup); block entity renderers 17 / 17; blocks with attributes 20 (6 of them crystal clusters), 105 attributes; items, entities, recipes, packets: none in this part
HOOKS: 15-18 block entities, 19-20 screens and hopper insertion, 23-26 set_block and sounds, 27-30 interact entity, 38 redstone, 40 network; block entity renderers are not in the hook table
CORE: inventory (stacks, 27, 32 and 9+2 slot stores), side, util TickTimer and XorShift64
OPEN: 4
CHECK: 202 problems left, all 'no ticket covers' for things other parts own (proved with a temporary ticket covering the rest: the check then passed).

## Resolution

### 2026-12-27T22:34:43Z · @conductor

Block entities part of thaumrust_3 specified: 15 block entities, 15 GUI classes, 17 renderers, 105 attributes on 20 blocks, 66 tickets; this part's lines pass the ticket check.
