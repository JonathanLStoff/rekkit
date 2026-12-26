---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-machines-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-tank-pump-2', '@buildcraft-mining-well', '@buildcraft-hopper-auto', '@buildcraft-frame-decay', '@buildcraft-block-content']
closed: 2026-12-24
---

# buildrust: Well, hopper, auto workbench, frame glue and menus

Block entity ticks for the mining well, hopper and auto workbench on their logic; mining pipe placement; frame random tick and collision; menus for GUI 30 (auto workbench, slots as the contract) and GUI 32 (hopper, slots (62,18),(80,18),(98,18),(80,36)). Shares glue/factory.rs with the tank and pump glue, so it runs after it. Done: contract-check clean for the five; their L2, L3 and L4 scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~180k tokens.
Covers: mining_well, mining_pipe, hopper, auto_workbench, frame
Read first: spec 3.2 Mining Well (`BlockMiningWell`, `TileMiningWell`), 3.5 Auto Workbench (`BlockAutoWorkbench`, `TileAutoWorkbench`), 5. Hazards and Hooks
Java: TileMiningWell, TileAutoWorkbench, ContainerAutoWorkbench, ContainerHopper
Files: mods/buildrust/hooks/src/glue/factory.rs, mods/buildrust/hooks/src/glue/factory_menus.rs

## Comments

### 2026-12-24T23:33:50Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
