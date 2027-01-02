---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-liquids
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-liquid-transport', '@buildcraft-pipe-wire', '@buildcraft-glue-pipe']
closed: 2026-12-24
---

# buildrust: Glue: liquid pipes fluid tanks and flow

Engine glue for liquid pipes: fill and drain against tanks and machines in the engine's fluid API, connection to tanks and IMachine liquid managers, the per-tick flow from the liquid domain code, destruction for void. Namespace check first. Done: contract-check OWNER=hook-engineer clean for the eight liquid pipes; their level 3 scenarios for fill and drain pass.

Size: ~130k tokens.
Covers: pipe_liquids_wood, pipe_liquids_cobblestone, pipe_liquids_stone, pipe_liquids_iron, pipe_liquids_gold, pipe_liquids_emerald, pipe_liquids_void, pipe_liquids_sandstone
Read first: spec 2.2 Pipe Network Mechanics, 6.3 Features (subsystems)
Java: PipeTransportLiquids:327-345
Files: mods/buildrust/hooks/src/glue/pipe_liquids.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
