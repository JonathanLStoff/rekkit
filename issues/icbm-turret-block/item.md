---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-block
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-sentry', '@icbm-contracts-sentry-2', '@icbm-gun-turret', '@icbm-multiblock-filler']
---

# rustbm: Turret block: placement, redstone, break, click, types

Register the turret block (id config 3517, hardness 50, resistance 100, meta 0 gun and 1 railgun, custom render id, not opaque). Placement needs the platform below; neighbour loss drops it; redstone goes to the railgun; click falls through to the platform below. Done: make contract-check clean for gun_turret and railgun blocks; their level 1 and 3 scenarios pass. Mounting: the railgun tile is an IMultiBlock and so an IBlockActivate (TileEntityRailgun#onActivated): a right click on either half mounts the player, a second click dismounts and throws them up 3.0; the upper half is multiblock_filler.

Size: ~120k tokens.
Covers: gun_turret, railgun
Read first: spec Sentry turrets: turret block, Sentry turrets: registration and ids
Java: BlockTurret#onMachineActivated, BlockTurret#createNewTileEntity, BlockTurret#d
Files: mods/icbm/hooks/src/glue/sentry/turret.rs
