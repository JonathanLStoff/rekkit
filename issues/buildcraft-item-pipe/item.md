---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-items-kinds
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-travelling-items']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Item pipe kinds: stone, gold, diamond filter, iron side, void

Pure Rust per-kind rules: stone speed drops 0.005 per block (floor 0.01) with no routing filter; gold speed doubles per block, capped at 0.3 (30x normal), floor 0.01; diamond has 9 filter slots per side (item id match, subtype match if damageable, unfiltered sides route by default); iron routes only out of its stored side (wrench and redstone change it, wood and structure cobblestone skipped); void destroys items (stack size 0). Done: contract-check OWNER=domain-builder clean for the six kinds; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: pipe_items_stone, pipe_items_gold, pipe_items_diamond, pipe_items_void, pipe_items_cobblestone, pipe_items_sandstone
Read first: spec 6.2 Items, 2.2 Pipe Network Mechanics
Java: PipeItemsStone:29-37, PipeItemsGold:30-42, PipeItemsDiamond:33-62, PipeLogicIron:80-82, PipeItemsVoid:27-29
Files: mods/buildrust/src/transport/item_kinds.rs, mods/buildrust/src/transport/filter.rs

## Resolution

### 2026-12-24T22:18:29Z · @conductor

filter.rs, item_kinds.rs, and the void pipe in items.rs, from the Java. Scenarios come with the item glue.
