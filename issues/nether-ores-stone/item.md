---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
labels:
- mod:rusty_nether_ores
- role:hook-engineer
- step:8
- ticket
- key:nether-ores-stone
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Hellfish use stone as silverfish do

Found by the parity recheck (nether-ores-7), confirmed in the Java. `EntityHellfish#func_70626_be` (EntityHellfish.java:31-34) calls `super.func_70626_be()`, the 1.7.10 silverfish's own turn, with the call countdown saved and put back, before its own calling and hiding. So the original hellfish also hides in stone and calls silverfish out of infested blocks. The port removes both goals. The spec is corrected ("Hellfish calling and hiding", "Hellfish on Horizon").

1. `mods/rusty_nether_ores/hooks/src/hellfish.rs`: keep the template's `SilverfishWakeUpFriendsGoal` and `SilverfishMergeWithStoneGoal`. Remove `set_goals` (its stroll was the merge goal's) and its test; keep the notes `entity_join_level` starts. Check in the engine that the wake-up goal hears the hurt of a mob of our kind on the silverfish template, and that both goals leave our own calling and hiding of netherrack working (the merge goal's stroll now moves it, as `set_goals`' stroll did). If the engine does not start the wake-up goal for our kind, say so in the report with file and line; do not work round it with a copy of the goal.
2. Remove the empty hooks `hellfish::block_changed` and `hellfish::finalize_spawn` and their wiring in `lib.rs`.

Do not build the game; a suite is playing. `cargo test`, `clippy` and `fmt` of the hooks crate are enough, with 4 jobs (`CARGO_BUILD_JOBS=4`). Scenarios are another ticket's.

## Resolution

### 2026-12-28T01:51:41Z · @conductor

Both silverfish goals kept, stubs removed; 52 hook tests, clippy, fmt, check-mods and agent-gate pass. Live proof: hellfish_swarm on the next build.

## Comments

### 2026-12-28T01:53:13Z · @hook-engineer

[hook-engineer] done: The hellfish keeps the silverfish template's wake-up and merge-with-stone goals; set_goals and the two empty hooks are gone. The engine code runs both goals for our kind; not played in the game.
Files: mods/rusty_nether_ores/hooks/src/hellfish.rs, mods/rusty_nether_ores/hooks/src/lib.rs
HOOKS: entity_join_level -> hellfish::entity_join_level -> starts the notes only. general_entity_tick (part) -> own calling and hiding of netherrack, unchanged. Removed: hellfish::block_changed, hellfish::finalize_spawn and wiring (hazards::block_changed stays). set_goals had no test of its own, so no test was removed.
ENGINE (read, horizon/crates/horizon-client/src): mobs.rs:507-515 gives a mod type its template's species; mobs/hostile.rs:68-74 adds both goals by species; mobs/ai.rs:4577-4578 calls silverfish_hurt by species, which sets the countdown (hostile.rs:111) that the wake-up goal reads (hostile.rs:129). The wake-up goal only takes minecraft:infested_* and the merge goal only the vanilla hosts, so neither touches netherrack or hellfish_netherrack. Our countdown is separate from the engine's. The merge goal strolls with the same speed 1.0 and interval 10 as the removed stroll, and does not start with a target or a path. A hellfish that merged is not ticked by our part (game/mobs/creatures/template_tick.rs, tick_template_mob).
GAPS: none.
CHECK: make check-mods pass; make agent-gate pass; cargo test 52 passed; clippy -D warnings and fmt clean. Game not built or started; no scenario covers stone yet (another ticket's).

### 2026-12-28T01:53:13Z · @conductor

Report filed, status not changed to done: issuectl close nether-ores-stone: Error: validation: issue nether-ores-stone already has a closing status (fixed); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).
