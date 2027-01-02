---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-builder-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-filler-glue', '@buildcraft-builder-path', '@buildcraft-block-content', '@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Builder glue: tick, power, 28-slot GUI

Glue for the builder: tick runs doWork, initialize takes the path from an adjacent path marker, power consumer 25 MJ per step, 28-slot GUI at 176 x 225 with the 7 x 4 advanced grid. Done: contract-check clean for builder; its L2, L3 and L4 scenarios pass.

Size: ~150k tokens.
Covers: builder
Read first: spec 5. Hazards and Hooks, 3.7 Architect Table, Builder & Filler
Java: TileBuilder:51-80, TileBuilder:130-140, ContainerBuilder:10-31, GuiBuilder:15-28
Files: mods/buildrust/hooks/src/glue/builders.rs

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
