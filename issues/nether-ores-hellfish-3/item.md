---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: hellfish and armed ores are not spawned in a level the player is not in

Role hook-engineer. mods/rusty_nether_ores/hooks/src/hazards.rs, server_tick: it handles the waiting blocks of every level at ServerTickEnd, when only one level is in place, and LevelRef::spawn_entity returns None for the others, so hellfish::release (hellfish.rs) and probably armed_ore::arm (armed_ore.rs:197, the same call) do nothing there. BlockHellfish.java:38-41 and 47-54 free one in any world. Fix: add level_tick_post(host: HostSide, event: &mut LevelTickPostEvent) in lib.rs (HostSide::Server only, as mods/buildrust/hooks/src/lib.rs does) and move the loop body of server_tick there, taking only the waiting entry of event.level's dimension (a new Breaks::take_level(dimension) removing it from `waiting`). At ServerTickEnd only clear `notes`; end_tick must no longer take `waiting`, server_stopped must still clear both. Check there that the break notes still last long enough for player_destroyed_block. Add a unit test that taking one level leaves the other's queue. Proof: hellfish_worldgen 'a new Nether chunk has hellfish netherrack and no hellfish'.

## Resolution

### 2026-12-28T03:55:22Z · @conductor

The scenario 'removed in a world the player is not in, it frees one hellfish' passes.
