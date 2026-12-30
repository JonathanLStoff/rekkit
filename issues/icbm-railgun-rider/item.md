---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-railgun-rider
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-railgun-charge', '@icbm-turret-seat-2']
---

# rustbm: Railgun: rider mounting and aim

Build the rider: mount by right click (seat spawned server side), pitch clamp -45..30, yaw copied, dismount by a second click, rotation packets 1 and 3. Done: make contract-check clean for rider_aim; its level 4 scenarios pass. Mounting: the railgun tile is an IMultiBlock and so an IBlockActivate (TileEntityRailgun#onActivated): a right click on either half mounts the player, a second click dismounts and throws them up 3.0; the upper half is multiblock_filler.

Size: ~120k tokens.
Covers: rider_aim
Read first: spec Sentry turrets: railgun
Java: TileEntityRailgun#mount, TileEntityRailgun#handlePacketData, TileEntityRailgun#onActivated, TileEntityRailgun#rayTrace
Files: mods/icbm/src/sentry/turret.rs
