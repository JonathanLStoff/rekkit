---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-thrown
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-7', '@gravity-gun-contracts-8', '@gravity-gun-pull', '@gravity-gun-holding', '@gravity-gun-settings-2', '@gravity-gun-launch']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Thrown things hurt, thrown creepers explode

thrown.rs: once per server tick after holding, the four steps of 'Thrown things' for each entry of held.rs's thrown list. Keep entries by UUID and drop those whose entity is gone. An exploded creeper is removed once. Done: builds; unit tests for the damage formula (a pig on a pig, an iron golem on a chicken, speed below 0.4 gives none); the thrown_damage and thrown_creepers scenarios pass.

Size: ~150k tokens.
Covers: thrown_damage, thrown_creepers
Read first: spec Thrown things, 2.8 Thrown things hurt, 2.9 Thrown creepers explode
Java: TickHandlerServer:111-219
Files: mods/gravrust_gun/hooks/src/thrown.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T18:54:56Z · @hook-engineer

[hook-engineer] done: Thrown things hurt what they hit and themselves when they land, and thrown creepers explode by the setting. Builds, unit tests and clippy pass; the 17 game scenarios have not been played.
Files: mods/gravrust_gun/hooks/src/thrown.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/gun.rs, mods/gravrust_gun/hooks/src/targeting.rs
STATUS: done. NOT VERIFIED: the thrown_damage and thrown_creepers scenarios, which need the game (the conductor runs them).
HOOKS: server_tick (ServerTickEnd, through hold::after_holding, after the pull) -> thrown::tick: for each thrown UUID, damage to the nearest entity on its way, creeper blast, landing damage and leaving the list, or its speed noted again. Entries whose entity is gone are dropped.
OUTSIDE thrown.rs/lib.rs: hold.rs calls thrown::tick; gun::touches and targeting::border are now pub. gun.rs, targeting.rs and held.rs had changes by someone else while I worked (measured_position, is_full_cube, can_pay...); I kept them and use measured_position for the way.
CHOICES: the creeper uses the engine's entity_detonate, documented as the creeper's own explosion with the entity gone after it; mobGriefing and the doubled powered radius are left to it and are for the scenarios to confirm. The arrow damage names the thrower as both direct and causing entity, meant to push the victim away from the thrower as in the original; the original's direct entity is a new arrow. A thing whose way starts inside another's grown box hits it on the way out, as I understand the 1.4.7 box test (not read in the Java).
GAPS: horizontal/vertical collision only for living entities.
CHECK: make check-mods MOD=gravrust_gun pass and agent-gate pass (both before a last two-line change in thrown.rs to measured_position); hooks-cargo test (68 passed), clippy -D warnings and fmt --check pass after it.

## Resolution

### 2026-12-28T18:54:57Z · @conductor

Thrown things hurt what they hit and themselves when they land, and thrown creepers explode by the setting. Builds, unit tests and clippy pass; the 17 game scenarios have not been played.
