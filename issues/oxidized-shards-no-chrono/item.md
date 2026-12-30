---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-7
labels:
- ticket
- step:7
- mod:oxidized_shards
- role:hook-engineer
blocked_by: ['@oxidized-shards-end-sky']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the bat season without chrono

The game's own build of the mod fails: `chrono` is no crate a packaged mod gets (scripts/package_hooks.py passes mod_api, rekkit_hooks, rekkit_core, the mod's own crate, serde, serde_json and log).

Take chrono out of mods/oxidized_shards/hooks/Cargo.toml and hooks/src/cage.rs. Read today's month and day from std::time::SystemTime (days since 1970 to a civil date: a small pure function in src/spawn_rules.rs with unit tests: 1970-01-01, a 29 February, 20 October and 3 November). Without a time zone this is the UTC date; say so in the comment (the original took the computer's local date; a few hours' difference at the two ends of the season is accepted).

Files: mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/src/spawn_rules.rs
Compile and test the hooks crate with make hooks-cargo MOD=oxidized_shards CMD=test.
Done when: make agent-gate MOD=oxidized_shards passes and no chrono is left in the mod.

## Comments

### 2026-12-28T20:30:59Z · @hook-engineer

[hook-engineer] done: The bat season reads the UTC date from std::time::SystemTime through spawn_rules::month_and_day; no chrono is left in the mod.
Files: mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/src/spawn_rules.rs
STATUS: done
HOOKS: Spot::is_bat_season (cage.rs) -> gives today's UTC month and day, from spawn_rules::month_and_day, to spawn_rules::is_bat_season
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo CMD=test pass (58, run before a last formatting-only line break in cage.rs)
The working copy already had the chrono dependency and its calls removed (uncommitted, with the date function and its tests in cage.rs). This ticket moved both to spawn_rules.rs as asked, removed a leftover comment in Cargo.toml and stated the accepted UTC difference in the comment. The packaged build in the game was not run: that is the conductor's.

## Resolution

### 2026-12-28T20:31:00Z · @conductor

The bat season reads the UTC date from std::time::SystemTime through spawn_rules::month_and_day; no chrono is left in the mod.
