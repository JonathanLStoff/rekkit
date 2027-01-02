---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-tank-pump-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-tank-pump', '@buildcraft-block-content']
closed: 2026-12-24
---

# buildrust: Tank and pump glue: fluid faces, bucket fill

Fluid tanks per face: the tank and pump expose their liquid on every face the contract names. Right-click on a tank fills it from a bucket and draws from it into an empty bucket. The pump ticks the flood fill and feeds the adjacent tank. Creates glue/factory.rs for the other factory glue tickets. Done: contract-check clean for tank and pump; their L2, L3 and L4 scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~120k tokens.
Covers: tank, pump
Read first: spec 3.3 Pump (`BlockPump`, `TilePump`), 5. Hazards and Hooks
Java: BlockTank, TileTank#moveLiquidBelow
Files: mods/buildrust/hooks/src/glue/fluids.rs

## Comments

### 2026-12-24T23:33:50Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
