---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-action-queue
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-turret-base']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Action queue and patrol

Build the action queue (Idle, RotateTo, RotateBy, Repeat) and the patrol sweep. Fix ActionRotateBy so each axis compares its own current angle with its own target (the desync fix). Keep the pitch modulo quirk. Done: make contract-check clean for turret_patrol; its level 3 scenarios pass; a rotate-by ends.

Size: ~150k tokens.
Covers: turret_patrol
Read first: spec Sentry turrets: action queue
Java: ActionManager#onUpdate, ActionRotateTo#onUpdateTask, ActionRotateBy#onUpdateTask, ActionRepeat#onTaskEnd, ActionIdle#onUpdateTask, TileEntityAutoTurret#onUpdate
Files: mods/icbm/src/sentry/turret.rs

## Comments

### 2026-12-28T09:42:19Z · @domain-builder

[domain-builder] done: Turret action queue (Idle, RotateTo, RotateBy, Repeat) and the random patrol sweep added to sentry/turret.rs; RotateBy compares each axis with its own target; make contract-check clean for turret_patrol.
Files: mods/icbm/src/sentry/turret.rs
STATUS: done. FILES: mods/icbm/src/sentry/turret.rs (added after angle_dif; existing code and its tests untouched; two new test modules queue_tests and the existing tests). TEST: cargo fmt clean; cargo clippy -q --all-targets -- -D warnings: 0 errors; cargo test -q --manifest-path mods/icbm/Cargo.toml: 53 passed, 0 failed (includes 2 queue tests: rotate-by ends on its target, sweep draws in the original order). make contract-check MOD=rustbm OWNER=domain-builder: 'rustbm matches its contract for domain-builder.' DEFERRED: queue NBT save and restore (the per-action keys, and the Repeat counters, need the glue to store Queue; no pure API for it yet, and the ticket does not cover saving). ActionSearchTarget and ActionKillTarget are not in this ticket and are not built. Design: Queue { tasks: Vec<Action>, current, last, run } runs one action per update and moves on like ActionManager.onUpdate; start/step/end are pure; patrol(turret, roll) runs one tick and redraws the six-step sweep when the queue is empty, roll(n) returns 0..n in the original's draw order. The Java's 'fresh copy' after each non-repeat action is not needed: Idle, RotateTo and RotateBy hold no state in the slot (their Runner is set at start), and Repeat keeps its counters in the slot. Two decisions beyond the literal text: (1) RotateTo and RotateBy write the owner's yaw target through wrap180, the same wrap Turret::update_rotation applies every tick; without it a target of 350 never matches a yaw of -10 and the action never ends. (2) Yaw and pitch wrap use the original's +/- loops; a non-finite argument would loop forever, so the caller must pass finite values. Idle with ticks not positive uses 20 (the default). The tick counter (ticks) is not kept: nothing reads it.

## Resolution

### 2026-12-28T09:42:19Z · @conductor

Turret action queue (Idle, RotateTo, RotateBy, Repeat) and the random patrol sweep added to sentry/turret.rs; RotateBy compares each axis with its own target; make contract-check clean for turret_patr
