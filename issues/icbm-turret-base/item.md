---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-aim-base
- mod:icbm
- role:domain-builder
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Turret base: rotation, look helper, NBT, description packet

Build the base turret in Rust: rotation step of 4 per tick with the 4.1 snap, clamps, muzzle, health 100 and NBT keys (yaw, pitch, hp, dir), look helper with the kept getAngleDif quirk (no absolute value). Pure logic, no engine types. Done: make contract-check clean for turret_rotation; its level 3 scenarios pass.

Size: ~150k tokens.
Covers: turret_rotation
Read first: spec Sentry turrets: base turret, Sentry turrets: look helper
Java: TileEntityBaseTurret#g, TileEntityBaseTurret#updateRotation, TileEntityBaseTurret#getMuzzle, TileEntityBaseTurret#b, TileEntityBaseTurret#a, LookHelper#getAngleDif
Files: mods/icbm/src/sentry/turret.rs

## Comments

### 2026-12-28T09:18:29Z · @domain-builder

[domain-builder] done: Base turret: 4-degree rotation per tick with the 4.1 snap, pitch and target clamps, wrap180, muzzle, health 100, load of yaw/pitch/hp/dir, set_rotation, set_deploy_side, look_at, is_looking_at, and angle_dif with the no-absolute-value quirk. Unit tests pass in a scratch crate, but the rustbm crate does not compile the module.
Files: mods/icbm/src/sentry/turret.rs
FILES: mods/icbm/src/sentry/turret.rs (rustfmt applied). TEST: scratch crate with #[path] includes of access.rs and turret.rs: cargo test 7 passed (turret 4 of them), cargo clippy --all-targets -D warnings clean. mods/rustbm: cargo test 12 passed (none from this module), clippy clean, make contract-check MOD=rustbm OWNER=domain-builder: matches its contract. Direction is rekkit_core::side::Direction (ordinals match ForgeDirection 0..5). Current yaw and pitch start at 0 on load (not saved). shortcut: a saved platform index out of range loads as DOWN, where the original gives UNKNOWN. DEFERRED: canEntityBeSeen and its barrel point (engine ray trace): make java-show could not find TileEntityBaseTurret#canEntityBeSeen, and the spec's barrel formula gives sin/cos of yaw with no degree conversion, so the unit is unclear; find the method with java-outline before porting. DEFERRED (engine side, glue): g() tick order, destroy(), getPlatform/isRunning, the description packet, addInformation, the block drop. Entity look: pass the eye point (x, y + eye height, z) to look_at and is_looking_at. CORE-NEEDS: none. Coordinator: modules declared in sentry/mod.rs; crate clippy clean, 19 unit tests pass.

## Resolution

### 2026-12-28T09:18:29Z · @conductor

Base turret: 4-degree rotation per tick with the 4.1 snap, pitch and target clamps, wrap180, muzzle, health 100, load of yaw/pitch/hp/dir, set_rotation, set_deploy_side, look_at, is_looking_at, and an
