---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-quarry-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-quarry-area', '@buildcraft-block-content']
closed: 2026-12-24
---

# buildrust: Quarry glue: tick, chunk forcing, wrench

Block entity tick on the quarry logic; forces the chunk while running and reports a chat message and stops when no chunk slot is free; wrench resets the area; placement faces away from the player. Done: contract-check clean for quarry; its L3 to L5 scenarios and the quarry_chunkload scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~130k tokens.
Covers: quarry, quarry_chunkload
Read first: spec 3.1 Quarry (`BlockQuarry`, `TileQuarry`), 5. Hazards and Hooks
Java: TileQuarry
Files: mods/buildrust/hooks/src/glue/quarry.rs

## Comments

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
