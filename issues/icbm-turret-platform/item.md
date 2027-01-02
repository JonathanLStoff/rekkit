---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_platform-block-tile
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-platform-access', '@icbm-platform-terminal', '@icbm-contracts-sentry', '@icbm-contracts-sentry-2', '@icbm-base-joule']
---

# rustbm: Turret platform: block, tile state, slots, power (sim and hooks)

The platform block and tile: 16 slots (12 ammunition, 4 upgrades, stack 64), sides expose slots 0-11 on all six faces, hasAmmunition and useAmmunition, energy pass-through (request = turret request at turret volts, store capped at the request, over-voltage sets air and explodes 1.5), destroy and destroy-turret, placement owner, right-click rules, container slot layout and shift-click rules, NBT Items, wattsReceived and Users. Keep the getUpgrades loop bug and name it. Guard every null and cast. Turret numbers come from the turret slice. Done: contract-check clean for turret_platform; its level 1, 3, 5 and 6 scenarios pass.

Size: ~170k tokens.
Covers: turret_platform
Read first: spec sentry_platform: turret platform block (turret_platform), sentry_platform: tile state and slots
Java: BlockTurretPlatform:10-59, ContainerTurretPlatform:9-88, TileEntityTurretPlatform:13-131, TileEntityTurretPlatform:134-224
Files: mods/icbm/src/sentry/ammo.rs, mods/icbm/hooks/src/glue/sentry/ammo.rs
