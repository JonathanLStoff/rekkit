---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-gun
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-auto-targeting', '@icbm-ammunition-items']
---

# rustbm: Gun turret: shots, damage, power, shell

Build the gun: 10 J per shot from the platform, one conventional bullet used even on a miss, 3 damage at 90%, knockback strength 0, shell spawned at 90% with a 20-tick pickup delay, sound rustbm.machinegun, redstone stop, range 15 + 10 per Capacity. Done: make contract-check clean for gun_fire; its level 3 scenarios pass.

Size: ~150k tokens.
Covers: gun_fire
Read first: spec Sentry turrets: gun turret
Java: TileEntityGunTurret#onWeaponActivated, TileEntityGunTurret#isRunning, TileEntityGunTurret#getDetectRange
Files: mods/icbm/src/sentry/turret.rs
