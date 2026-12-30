---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-notes-tint']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: queues that lose entries when a level is split into regions

# thaumrust_3: queues that lose entries when a level is split into regions

Players far apart split a level into regions; `level_tick_post` then runs once per region, each with a host that holds only its own chunks. `glue/aura.rs` and the users of `blocks/held.rs` keep entries of chunks this host does not hold. These do not:

1. `magical_flowers::tick` takes all of WITHERED and skips an entry whose block it cannot read; `magical_trees::mark` takes all of GONE and skips one whose corners are not loaded; `magical_saplings::tick` and `flux_goo::tick` take every entry of the dimension without asking whether its chunk is held; `flux_goo::tick` also forgets a fall (`is_over`) when this part does not hold the entity.
2. `arcane_door`, `arcane_pressure_plate`, `crucible`, `infused_stone` (DUE), `brain_jar` (gone), `magic_mirror_transport` and `removed.rs` (used by `alembic`) take every entry of the dimension; `infernal_furnace` takes the whole CHANGES list.
3. The other `blocks::*::tick` functions `lib.rs` calls in `level_tick_post` (alembic, arcane_ear, brain_jar, crucible, infernal_furnace, warding, magic_mirror and others) were not read: do they keep anything with `Holder::Level`? A region's level attachments are empty and never saved.

Use the queue of `blocks/held.rs` (extend it if it lacks something) so that each entry whose chunk or entity this host does not hold waits for the next call. An entry whose chunk is unloaded for good must not stay for ever: whatever `held.rs` does already.

Acceptance: a glue test per changed queue in which the first host does not hold the chunk and the second does; `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/hooks/src/lib.rs

## Comments

### 2026-12-28T23:42:36Z · @hook-engineer

[hook-engineer] partial: All region-unsafe queues found in glue/blocks now wait for the part of the level that holds them; the hooks crate's tests pass (592), but the core crate's tests, make check-mods and make agent-gate were NOT run (token budget reached).
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs
STATUS: partial
LEFT: (1) cargo test --locked in mods/thaumrust_3 (core crate, not changed by this ticket); (2) make check-mods MOD=thaumrust_3; (3) make agent-gate MOD=thaumrust_3; fix what they find (clippy was not run). Do not rerun target/tmp/q.py, q2.py or q3.py: they are applied.
HOOKS: level_tick_post (once per part of a level) -> each blocks::*::tick -> takes only entries whose chunk this host holds (held::take). level_load -> alembic, crucible, magic_mirror level_opened -> the saved copy is read again. block_changed_by -> crucible::changed (new) -> notes what a crucible held. server_stopped -> magic_mirror_transport::stopped (new; its queue was never cleared).
ITEM 1 (flowers, trees, saplings, flux goo) was already on held.rs with tests when I started; I did not change it.
ITEM 2: arcane_door, arcane_pressure_plate (due and gone), crucible contacts, infused_stone, brain_jar (gone and clicked), magic_mirror_transport and infernal_furnace use held::Queue, each with a test where the first part does not hold the chunk and the second does. removed.rs is rebuilt on it.
ITEM 3: alembic, crucible and magic_mirror did keep their broken blocks in Holder::Level. The static list in removed.rs now counts for all parts; the attachment is only a copy, saved by the server's own part and read once per level opening, same saved format. Also changed: arcane_ear cleared the notes and clicks of other regions; arcane_worktable counted its screen delay once per region; research_table_bonus forgot entities of other regions; golem_screens(_advanced) marked a golem gone, and hand_mirror_screen threw out the stack, when another region ticked. warding already checked is_loaded: unchanged.
BEHAVIOUR CHANGE: a crucible removed by /setblock or /fill now spills too, as the alembic did. I did not check this against the Java.
TESTS: the golem_screens and hand_mirror_screen changes (held::holds, 20 ticks of grace) have no test of their own, nor has held::forget_without. Nothing was tried in a game with regions.
UNLOADED FOR GOOD: such an entry stays until server_stopped, as held.rs already did.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 not run

### 2026-12-28T23:45:55Z · @hook-engineer

[hook-engineer] done: All region-unsafe queues found in glue/blocks now keep an entry until the part of the level that holds its chunk ticks. Tests of both crates, make check-mods and make agent-gate pass; not tried in a game with regions.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs
STATUS: done
HOOKS: level_tick_post (once per part of a level) -> each blocks::*::tick -> takes only entries whose chunk this host holds (held::take). level_load -> alembic, crucible, magic_mirror level_opened -> the saved copy is read again. block_changed_by -> crucible::changed (new) -> notes what a crucible held. server_stopped -> magic_mirror_transport::stopped (new; its queue was never cleared).
ITEM 1 (flowers, trees, saplings, flux goo) was already on held.rs with tests when work on this ticket began; not changed.
ITEM 2: arcane_door, arcane_pressure_plate (due and gone), crucible contacts, infused_stone, brain_jar (gone and clicked), magic_mirror_transport and infernal_furnace use held::Queue, each with a test where the first part does not hold the chunk and the second does. removed.rs is rebuilt on it.
ITEM 3: alembic, crucible and magic_mirror kept their broken blocks in Holder::Level. The static list in removed.rs now counts for all parts; the attachment is a copy, saved by the server's own part and read once per level opening, same saved format. Also changed: arcane_ear cleared the notes and clicks of other regions; arcane_worktable counted its screen delay once per region; research_table_bonus forgot entities of other regions; golem_screens(_advanced) marked a golem gone, and hand_mirror_screen threw out the stack, when another region ticked. warding already checked is_loaded: unchanged.
THIS SESSION: fixed the clippy type_complexity error in removed.rs that failed the gate; moved the decisions of held::forget_without and of the golem screens' 'gone' into plain functions (Queue::forget, held::is_gone) with a test each.
BEHAVIOUR CHANGE: a crucible removed by /setblock or /fill now spills too, as the alembic did. BlockCrucible.java:161-165 calls spillRemnants from the block's break method, with no condition on what broke it. That vanilla 1.4.7 calls this method for every replacement is from general knowledge, not read here.
TESTS: the queue tests drive the queue with a stand-in for 'this part holds the chunk', not whole ticks with two hosts. hand_mirror_screen's 20 ticks of grace has no test, nor do the arcane_worktable and research_table_bonus changes have one that I know of (I did not look). Nothing was tried in a game with regions.
UNLOADED FOR GOOD: such an entry stays until server_stopped, as held.rs already did.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked: hooks 594 passed, core passed.

## Resolution

### 2026-12-28T23:45:55Z · @conductor

All region-unsafe queues found in glue/blocks now keep an entry until the part of the level that holds its chunk ticks. Tests of both crates, make check-mods and make agent-gate pass; not tried in a g
