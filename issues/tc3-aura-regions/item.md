---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
blocked_by: ['@tc3-loose-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: one aura tick per level and game tick when a level is split into regions

# thaumrust_3: one aura tick per level and game tick, also when Horizon splits a level into regions

`level_tick_post` in `hooks/src/lib.rs` drives the aura store and several queues (magical flowers, magical trees, flux goo, world wands, the tools' tries). The engine source (`regions.rs`, `tick_region_phases`) says the event also runs once per region when a level is split into regions. The aura must advance exactly once per level and game tick, and an entry of a queue must be worked by the part that holds its chunk, never dropped by another part.

Read the engine's event through the horizon-hooks reference (`horizon/` is read only) and make both true: guard the aura store's step by level and game time, and leave a queue's entries whose chunk this host does not hold for the next call. Keep what a level without regions does unchanged (one call per tick was measured in a game).

Acceptance: unit tests that call the step twice for one game time (one advance), and that a queue entry outside the held chunks stays queued; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/worldgen, mods/thaumrust_3/hooks/src/glue/items

## Comments

### 2026-12-28T20:34:31Z · @hook-engineer

[hook-engineer] partial: The aura and the queues under glue/items and glue/worldgen are safe when a level is split into regions; the block queues the ticket also names (magical flowers, trees, saplings, flux goo) are in glue/blocks, which this ticket does not own, and still drop entries. Unit tests only, not played in a game with regions.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/waiting.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs
STATUS: partial (owned files done; glue/blocks queues are a follow_up).

HOOKS:
- level_load -> lib.rs level_load -> aura::level_opened reads the level's saved nodes into one store shared by all parts; greatwood and tower re-read their saved places.
- level_tick_post -> lib.rs level_tick_post -> runs for the server's part and for each region (regions.rs tick_region_phases). Aura: each part works the nodes in the chunks it holds, each chunk once per game time; the changes go out with the first call of a game time (a later part's changes go out one tick later); at most one flux event per level and game time, run by the part that holds its node.
- chunk_unload -> regen drops and logs an order whose chunk leaves.
- server_stopped -> aura::stopped clears the shared store.

FOUND: a region's world starts with empty level attachments (World::new in regions.rs) and level attachments are saved only by the server's part (saving.rs). So the old per-attachment aura store was not only a double tick: a region had its own, empty, unsaved aura. The same applied to the lists of unfilled spider nests and unfinished towers.

QUEUES: greatwood and tower use the new worldgen/waiting.rs (only the server's part saves). regen orders wait for the part with their chunks. Waiting wizards are kept up to 10 s while no part has them. Zephyr sweeps wait up to 5 s for the part that holds the player. Equal Trade swaps outside the held chunks stay queued. hilltop and worldgen/queue already waited for loaded chunks; silverwood only adds aura nodes; infused is global: these were left as they are.

CHANGED WITHOUT REGIONS: an Equal Trade swap, a flux event or a regen order whose chunk is not loaded now waits instead of being dropped.

LIMITS: with regions, Equal Trade does one swap per part and tick, not one per level. A node that moves into another part's chunk in its own turn could get a second turn at that game time. A level opened by a mod while the host is in another level reads its nodes at the first aura use there, assumed to come before it has regions. An aura change made after the server part's last tick before a stop is not saved.

TESTS: new unit tests for two parts and repeated calls at one game time, events waiting for their part, and entries outside the held chunks staying queued (waiting, regen, world_wands). The wizard and sweep changes have no unit test of their own (they need a host).

GAPS: none that block this; see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks: 519 passed, 0 failed.

### 2026-12-28T20:36:09Z · @hook-engineer

[hook-engineer] partial: The owned files were already finished by the earlier run and pass every check again; this run changed no code. Magical flowers, trees, saplings and flux goo still drop queue entries of another region: they are in glue/blocks, which this ticket does not own.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/waiting.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs
STATUS: partial. The files listed are the earlier run's changes; this run only re-checked them and read the four block ticks. To close the ticket, do the first two follow_ups (or give this ticket glue/blocks). Sending it again with the same owns list can add nothing.

HOOKS: level_tick_post -> lib.rs level_tick_post -> aura works each held node once per level and game time; the queues under glue/items and glue/worldgen keep entries outside the held chunks. level_load, chunk_unload and server_stopped are as in the earlier report on the ticket.

NOT DONE: the ticket's queues in glue/blocks (see follow_ups).
NOT TESTED: a game with regions; the waiting wizards and Zephyr sweeps have no unit test.
REPOSITORY: git ls-files lists none of aura.rs, lib.rs, waiting.rs, hooks/Cargo.toml or mod.json of thaumrust_3, so this work is not tracked by git here; the reason was not looked into (git check-ignore needs approval).

GAPS: no horizon gap found.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks: 519 passed, 0 failed.

### 2026-12-28T20:36:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T20:36:40Z · @conductor

Aura, items and worldgen queues done; the blocks' queues in tc3-region-blocks.
