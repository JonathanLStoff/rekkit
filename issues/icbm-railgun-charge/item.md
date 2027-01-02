---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-railgun-fire
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-turret-block', '@icbm-gun-turret', '@icbm-ammunition-items', '@icbm-contracts-sentry', '@icbm-contracts-sentry-2']
---

# rustbm: Railgun: charge, fire, explosions, shape

Build the railgun charge (70 ticks), fire (ray 2000, protection check via protection.rs from the carriers slice, bedrock kept, explosion 5 x 5 or 8 x 10), antimatter cube removal (silent setDead), store to zero, two-block shape. The railgun does not slew its rotation (kept). Done: make contract-check clean for railgun_charge and railgun_shape; their level 3 and 7 scenarios pass.

Size: ~180k tokens.
Covers: railgun_charge, railgun_shape
Read first: spec Sentry turrets: railgun
Java: TileEntityRailgun#onUpdate, TileEntityRailgun#onWeaponActivated, TileEntityRailgun#canActivateWeapon, TileEntityRailgun#onCreate, TileEntityRailgun#onDestroy, TileEntityRailgun#getMuzzle
Files: mods/icbm/src/sentry/turret.rs, mods/icbm/hooks/src/glue/sentry/turret.rs
