---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-machine-block
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-launchers', '@icbm-contracts-launchers-2', '@icbm-multiblock-filler', '@icbm-base-joule']
---

# rustbm: Shared machine block and item (placement, facing, wrench, redstone, break)

Build the one machine block for the seven kinds and its 13-damage item: canBePlacedAt by metadata, facing from yaw, tier from damage, right click and wrench to the tile (tools pass through), redstone to receptors, break drops the item and clears multiblock cells. Keep the d() axis quirk and name it. Done: make contract-check clean for machine and machine_item; their level 1, 3 and 5 scenarios pass. (There is no block `machine`: each of the 13 machines is its own block and item; the shared rules apply to all.)

Size: ~150k tokens.
Read first: spec ### Launchers: machine block
Java: BJiQi#canBePlacedAt, BJiQi#onMachineActivated, BJiQi#isBeingPowered, IBJiQi#placeBlockAt, BJiQi#getJiQiID
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs
