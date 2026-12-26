---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-items
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-travelling-items', '@buildcraft-item-pipe', '@buildcraft-item-extraction', '@buildcraft-pipe-wire', '@buildcraft-glue-pipe']
closed: 2026-12-24
---

# buildrust: Glue: item pipes moving entities and extraction

Engine glue for item pipes: items on the belt as entities, entering and leaving a pipe, drop at the input or output side, void destruction, extraction calls into the domain code, inventory access through the engine's container hooks. Namespace check first. Done: contract-check OWNER=hook-engineer clean for the ten item pipes; their level 3 scenarios for moving and dropping pass.

Size: ~150k tokens.
Covers: pipe_items_wood, pipe_items_cobblestone, pipe_items_stone, pipe_items_iron, pipe_items_gold, pipe_items_diamond, pipe_items_obsidian, pipe_items_emerald, pipe_items_void, pipe_items_sandstone
Read first: spec 2.2 Pipe Network Mechanics, 6.3 Features (subsystems)
Java: PipeTransportItems:57-94
Files: mods/buildrust/hooks/src/glue/pipe_items.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
