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
- key:nether-ores-every-level
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Free hellfish and arm ores in every level

Free hellfish and arm ores in every level, not only the one the player is in. Found by the live triage (nether-ores-hellfish-triage), from reading the code; the failing proof is hellfish_worldgen "a new Nether chunk has hellfish netherrack and no hellfish".

Cause: mods/rusty_nether_ores/hooks/src/hazards.rs, server_tick, works the waiting blocks of every level at ServerTickEnd, when only one level is in place, and LevelRef::spawn_entity returns None for the others. So hellfish::release (hellfish.rs) and probably armed_ore::arm (armed_ore.rs, the same call) do nothing there. The original frees and arms in any world (BlockHellfish.java:38-41, 47-54).

Fix: a `level_tick_post` hook in lib.rs (HostSide::Server only, as mods/buildrust/hooks/src/lib.rs does) that takes only the waiting entry of its own dimension and does what the loop body of server_tick does now. At ServerTickEnd only clear the break notes; server_stopped still clears both. Check that the notes still last long enough for player_destroyed_block, and that work queued for a level that is unloaded cannot stay for ever. Verify the cause first in the engine's own doc (`make hook-show NAME=level_tick_post`, `make hook-find TEXT="spawn entity"`), and say in the report if it is something else.

Done: a unit test shows that taking one level's queue leaves the other's; the crate's tests and clippy pass; make check-mods passes. Do not build or start the game: the conductor does.

Size: ~100k tokens.
Covers: hellfish_worldgen, exploding_ores, armed_ore
Read first: spec 2.1 Exploding ores, 2.5 Hellfish, Hook wiring
Java: BlockHellfish#spawnHellfish
Files: mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/lib.rs

## Comments

### 2026-12-28T01:17:49Z · @hook-engineer

[hook-engineer] done: Hellfish and armed ores left waiting by block_changed are now worked in each level's own level_tick_post, not all at ServerTickEnd.
Files: mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/lib.rs
STATUS: done. CAUSE: as the ticket says, confirmed from the engine docs only: level_spawn_entity answers None for 'a level not in place', and server_tick's doc says which level is in place there is not defined. armed_ore::arm makes the same call, so ores removed by neither a player nor an explosion had the same fault. HOOKS: level_tick_post (HostSide::Server) -> hazards::level_tick -> takes and works only its own dimension's queue; level_unload -> hazards::level_unload -> drops the closed level's queue; server_tick at ServerTickEnd -> clears break notes only; server_stopped -> clears both. Notes: on_destroyed_by_player and player_destroyed_block are in one break, so clearing at ServerTickEnd (unchanged) is long enough. A block changed after its level's tick now waits for that level's next tick; the queue stays bounded per level. CHECK: cargo test 52 passed (new: taking_one_levels_queue_leaves_the_others), clippy -D warnings clean, make check-mods pass, make agent-gate pass. NOT PROVEN in the game: hellfish_worldgen, exploding_ores and armed_ore need a rebuilt game and a live run. GAPS: none.

## Resolution

### 2026-12-28T01:17:50Z · @conductor

Hellfish and armed ores left waiting by block_changed are now worked in each level's own level_tick_post, not all at ServerTickEnd.
