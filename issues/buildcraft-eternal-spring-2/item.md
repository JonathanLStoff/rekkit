---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-spring-wrench-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-eternal-spring', '@buildcraft-block-content', '@buildcraft-item-content', '@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Eternal spring and wrench glue: tick, neighbour, wrench use

Glue for eternal_spring: random tick and neighbour change call the spring rule, world generation calls SpringPopulate. Glue for the wrench: right-click rotates the clicked machine through canWrench and calls wrenchUsed. Done: contract-check clean for eternal_spring and wrench; their L2 and L3 scenarios pass.

Size: ~80k tokens.
Covers: eternal_spring, wrench
Read first: spec 5. Hazards and Hooks, 4. World Generation & Fluids
Java: BlockSpring:1-29, ItemWrench:11-13
Files: mods/buildrust/hooks/src/glue/core.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
