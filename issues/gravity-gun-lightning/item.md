---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-lightning
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-7', '@gravity-gun-contracts-8', '@gravity-gun-thrown', '@gravity-gun-both']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Lightning supercharges guns

lightning.rs: entity_struck_by_lightning for players: each gravrust_gun:gravrust_gun in the inventory becomes gravrust_gun:supercharged_gravity_gun, name and other components kept, the strike not cancelled. Done: builds; the lightning_supercharge scenarios pass.

Size: ~50k tokens.
Covers: lightning_supercharge
Read first: spec Lightning and the gun
Files: mods/gravrust_gun/hooks/src/lightning.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T19:00:11Z · @hook-engineer

[hook-engineer] done: Lightning striking a player turns every normal gun they carry into a supercharged one; builds and passes the checks, the live scenarios are still to be played.
Files: mods/gravrust_gun/hooks/src/lightning.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done
HOOKS: entity_struck_by_lightning -> for a struck player, each gravrust_gun:gravrust_gun in slots 0-35 and 40 (off hand) is replaced in its slot by gravrust_gun:supercharged_gravity_gun with the same count and components; always returns Flow::Continue, so the player is still hurt. If a gun's components do not carry over, it stays a normal gun and an error is logged.
GAPS: none
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate pass; hooks clippy -D warnings clean; 69 unit tests pass (one new, on which slots and ids change; the component copy and the slot write have no unit test).
NOT RUN: the 4 lightning_supercharge scenarios, which need the game (the conductor's step). The ticket's 'scenarios pass' is therefore unconfirmed.
ALSO: removed the crate-wide allow(dead_code) from lib.rs, as its comment asked once every module is called; clippy is clean without it.

## Resolution

### 2026-12-28T19:00:11Z · @conductor

Lightning striking a player turns every normal gun they carry into a supercharged one; builds and passes the checks, the live scenarios are still to be played.
