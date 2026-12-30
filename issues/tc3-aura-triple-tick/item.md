---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: aura nodes run three times too fast (ticked once per dimension?)

Measured in the game: everything an aura node does by itself runs exactly three times too fast.

- Two nodes 6 blocks apart (0 of 40 and 40 of 40): after 60 ticks the empty one has 9 vis. A node has its turn once in 20 ticks (`UPDATE_TICKS`), so 3 is the most. No other node is near, and the total is kept (9 + 31).
- Regrowth: each of the two gains 1 vis about every 420 ticks instead of every 1200 (`AURA_REGEN_TICKS`).
- `src/aura/exchange.rs` itself is right (compared with `AuraCalculationThread#updateNode`), and its unit tests pass.

Likely cause: `glue/aura.rs` `tick()` is called from `lib.rs` `level_tick_post`, which the engine calls once for each level (overworld, nether, end). `with()` takes `host.dimension()`, not the event's level. If that is the overworld's in all three calls, one store is ticked three times a tick; `last_tick` does not stop it, because the levels' game times differ by a tick or two (`time query gametime` in the three dimensions: 297, 298, 300 in quick succession).

1. Find out what `host.dimension()`, `event.level` and `game_time` are in the three calls (a temporary log line, one short game; remove it again), and fix it so each level's nodes are ticked once per tick of that level.
2. Every other `tick(host)` in the same `level_tick_post` has the same question: flux goo, alembic, doors, pressure plates, mirrors, warding, tools, wands, worldgen queues, ... Check each and fix those that act three times or on the wrong level. Pass the event's level on, as `research_table_bonus::tick(host, event.level)` does, if that is the cause.
3. A test that fails with the old code.

Acceptance: `cargo test --locked` in `mods/thaumrust_3/hooks` passes; scenario "a drained node takes vis from a fuller neighbour until they are level" in `planning/mods/thaumrust_3.contract/aura_nodes.json` gives `p1 <= 17` ... `p2 + q2 <= 48` when played (say so if you could not play it).

## Comments

### 2026-12-28T19:48:17Z · @hook-engineer

[hook-engineer] blocked: Not a mod bug: aura nodes run at the right speed in game time. The 3x is the measurement: horizon-ctl `wait N` counts 20/s client ticks while the scenario runs the server at `tick rate 60`. No code changed; the scenario's fixed limits must be corrected by the test-smith.
HOOKS: none changed. A temporary log in lib.rs level_tick_post and glue/aura.rs was added, played and removed.
MEASURED: 960 logged calls of level_tick_post: host.dimension() == event.level == minecraft:overworld in all, all on the server thread, game_time +1 per call (600 per 600 calls). Nether and End made no call: Horizon ticks only levels with a player, forced chunks or a pregen task (levels.rs levels_to_tick), and enters each before its hook, so host.dimension() is the event's level there.
WAIT vs GAME TIME: rate 60: `wait 300` = 902 game ticks; rate 200: `wait 6000` = 60012.
TICKET'S EXPERIMENT REPEATED LIVE (0/40 and 40/40, 6 apart): rate 20, wait 60 = 62 game ticks -> 4 and 36; rate 20, wait 300 = 302 -> 14 and 28; rate 60, wait 60 = 184 -> 7 and 33; rate 60, wait 300 = 904 -> 21 and 21; rate 20, wait 1200 = 1202 -> 21 and 21 (sum 42: each regrew 1 in 1200).
OTHER tick(host) CALLS: read all of them; with one call per level tick none acts three times, and those that use host.dimension() use the right level. Not each played.
TEST: none added. There is no wrong old code for a test to fail on.
SCENARIO: 'a drained node takes vis ...' did not pass or fail in a complete harness run (my 590 s limit ended the run). As written, p1 <= 17 is wrong for the ~900 game ticks it really waits (21 measured); at rate 20 p1 was 14. The p2 + q2 <= 48 half was not played to its end.
SIDE EFFECT: the temporary log was in the shared tree from about 14:28 to 14:50, and its first version (until about 14:34) froze the server at world start. A game another agent built then has it: the one started 14:43:34 (pid 38444) prints TRIPLE lines; a freeze in a run built 14:28-14:34 is mine, rebuild.
CHECK: cargo test --locked pass (507); make check-mods pass; make agent-gate pass.

## Resolution

### 2026-12-28T19:49:31Z · @conductor

No mod fault: the scenarios left the game at tick rate 60, so a wait of 300 ran 900 game ticks. Fixed in scripts/e2e_harness.py (every scenario starts at tick rate 20) and in the contracts (they restore 20).
