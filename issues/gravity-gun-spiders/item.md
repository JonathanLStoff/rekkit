---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-spiders
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-9', '@gravity-gun-contracts-10', '@gravity-gun-held-2']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Spiders spin on 25 December

spiders.rs: the date once at server start (std only; UTC if there is no local time at hand, said in the notes); on 25 December remember each spider and cave spider that is held and, while it is off the ground and not held, turn it for every player in its level by entity_set_rotation_for. Nothing at all on other days. Done: builds; unit tests for the date from a timestamp (24, 25 and 26 December, a leap year) and the five angles; the scenario passes; the notes say what a forced date looks like in the game.

Size: ~60k tokens.
Covers: christmas_spiders
Read first: spec Christmas spiders
Files: mods/gravrust_gun/hooks/src/spiders.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T19:33:06Z · @hook-engineer

[hook-engineer] done: On 25 December (UTC, read at server start) a spider or cave spider that was held spins for the players in its level while in the air and not held; nothing on other days. Builds, 81 unit tests pass. Neither the scenarios nor the spin itself have been played in the game.
Files: mods/gravrust_gun/hooks/src/spiders.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done
HOOKS: server_started -> reads the date once; server_tick (end, last in hold::after_holding) -> remembers held spiders and turns the ones in the air with set_rotation_for; server_stopped -> forgets everything.
GAPS: none.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks-cargo test 81 passed, clippy -D warnings and fmt --check clean.
NOT RUN: the two christmas_spiders contract scenarios (the conductor starts the game). They test the other days only, and play wrong if the server starts on 25 December UTC.
DATE: UTC, since std has no local time, so the day starts and ends off local midnight by the time zone. It counts until the server stops, as the original's counts until the game closes.
FORCED DATE: there is no setting for it; put the computer's clock on 25 December (UTC) before opening the world. Expected from the code, NOT observed: let go of a spider high up and it turns round and round as it falls, 72 degrees a tick, a full turn every 5 ticks (4 a second); after landing it faces its real way. It does not spin while held. The client smooths rotation packets, so the turn may look less stepped than the original's.
FROM THE JAVA (TickHandlerClient#worldTick 85-100): landing does not take a spider off the list, only its death does, so one that was held spins again whenever it is in the air, also in a jump. Kept so.
DIFFERENCES: the head turns with the body (the original turns only the body), because I expect a client to turn the body of a mob that falls straight after its head; not checked in the engine. The real rotation is sent once when the spin ends, as players would otherwise keep the last angle. A spider that is unloaded is forgotten. The angle uses the level's game time, like pull.rs, so /time set does not shift it.

## Resolution

### 2026-12-28T19:33:07Z · @conductor

On 25 December (UTC, read at server start) a spider or cave spider that was held spins for the players in its level while in the air and not held; nothing on other days. Builds, 81 unit tests pass. Ne
