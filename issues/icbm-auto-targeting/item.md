---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-auto-targeting
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-action-queue']
---

# rustbm: Auto targeting: search, kill, validity and cooldown check

Build the search and kill queue: players' attackers first (null platform guarded), nearest valid otherwise; 10-tick grace; animals and creative players never targets; authorised players never targets; 10-degree aim test. Done: make contract-check clean for turret_ai; its level 3 scenarios pass.

Size: ~150k tokens.
Covers: turret_ai
Read first: spec Sentry turrets: auto targeting
Java: ActionSearchTarget#onUpdateTask, ActionKillTarget#onUpdateTask, TileEntityAutoTurret#isValidTarget, TileEntityAutoTurret#canActivateWeapon, TileEntityAutoTurret#getTargetingBox
Files: mods/icbm/src/sentry/turret.rs

## Comments

### 2026-12-28T10:38:49Z · @domain-builder

[domain-builder] partial: Search and kill queue (targeting.rs) and ammunition kinds, damage and stock countdown (ammo.rs) written; fmt, clippy -D warnings and 83 rustbm tests pass. Contract check not run; railgun damage and the glue side not done.
Files: mods/icbm/src/sentry/targeting.rs, mods/icbm/src/sentry/ammo.rs, mods/icbm/src/sentry/mod.rs
CHECK: cargo fmt --manifest-path mods/icbm/Cargo.toml ok; cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings exit 0; cargo test -q --manifest-path mods/icbm/Cargo.toml: 83 passed, 0 failed. TEST: pass. turret.rs had no detect range, cooldown (5), request (10 W) or aim tolerance; they are defined in targeting.rs (detect_range, COOLDOWN, SHOT_WATTS, AIM_TOLERANCE). Queue matches the Java: Search, Kill (runs search first, 10 grace holds then drops target), Repeat; Fire only when now % 5 == 0, watts >= 10, bullet present, platform linked, and aimed. Glue must pass the attacked body in the world slice and call look_at on Aim. DEFERRED: railgun damage and railgun shot (not in this slice of the spec); glue wiring of tick() and the shot side effects (10 W, one bullet, 90% hit roll, shell drop); contract-check turret_ai not run. CORE-NEEDS: none.

### 2026-12-28T14:52:13Z · @domain-builder

[domain-builder] partial: Read-only review of the existing targeting code against the spec and Java. No code changed, nothing run in game.
Matches by reading: task queue, authorised player's attacker first, nearest valid otherwise, animals/creative/authorised players excluded, 10 grace ticks, 10-degree aim, cooldown, watts and ammunition (mods/icbm/src/sentry/targeting.rs). Left: fix the scan height; decide whether Targeting::kill may search (the Java's kill task only waits); check that reading line of sight only for the aimed body is acceptable; write scenarios for the 5-tick cooldown, the 30-89 degree sweep and the 10-59 tick idle. Conductor handoff is in target/fleet/progress/icbm-auto-targeting.md.

### 2026-12-28T14:52:14Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
