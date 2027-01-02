---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: sentry_turrets

Part mode on the slice sentry_turrets: files in target/fleet/parts/icbm_slices/sentry_turrets.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:16:57Z · @spec-writer

[spec-writer] done: rustbm sentry_turrets slice: gun turret, railgun, turret seat, turret block, four ammo items; spec, features and 19 tickets written; make fleet-tickets MOD=rustbm CHECK=1 clean.
Files: planning/mods/icbm.parts/sentry_turrets.md, planning/mods/icbm.parts/sentry_turrets.features.json, planning/mods/icbm.tickets/sentry_turrets.json
Counts: blocks 2 (gun_turret, railgun; the turret block item is ItemBlockTurret, same ids), items 4 (bullet_shell, bullet, railgun_bullet, antimatter_bullet), entities 1 (turret_seat), multiblocks 1 (railgun_shape), features 6, tickets 19 (10 test-smith contract tickets in contract/contract_b pairs, 9 build tickets), 1590k tokens total. Keys of other slices: sentry_platform-block-tile (ammo.rs ordering, used in after). Needed from sentry_platform: TileEntityTurretPlatform API (wattsReceived, isRunning, getUpgrades(Capacity), hasAmmunition, useAmmunition, getUserAccess) and block id 3518 (turret_platform). Needed from carriers: protection.rs call used by the railgun (RustBMSentry.isProtected). Unread or unresolved: TileEntityTurretPlatform and BlockTurretPlatform (other slice), RustBMSentry serverStarting/worldSave/proxies, render classes (ModelSentryCannon, RenderGunTurret), BlockMulti/TileEntityMulti, IExplosive, aoi enum (only aoi.a used), player.aD() (no name in names.tsv), world.i (block update, name not checked). DamageSource lh.l = explosion2 per names.tsv. Did not run make fleet-inbox or make spec-merge as the slice brief says.

## Resolution

### 2026-12-28T08:16:57Z · @conductor

rustbm sentry_turrets slice: gun turret, railgun, turret seat, turret block, four ammo items; spec, features and 19 tickets written; make fleet-tickets MOD=rustbm CHECK=1 clean.
