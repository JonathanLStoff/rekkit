---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: nether-ores-8
---

# horizon: spawn_entity silently returns None for a loaded level that is not in place

level_spawn_mob and level_spawn_general need level_in_place, so a server_tick hook cannot spawn in a parked dimension and gets no reason. Either spawn there or return an error that says so.
