---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: soul-shards
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-29
closed_by: conductor
---

# The mod's log lines reach the game's log

Until now every `log::` line of this mod was lost: a hooks dll has its own `log` crate with no logger. `crates/rekkit_hooks/src/logging.rs` (merged) fixes that; the mod has to use it.

In `mods/oxidized_shards/hooks/src/lib.rs`, exactly as `mods/example_mod/hooks/src/lib.rs` does:
- `rekkit_hooks::logging::register()` as the first line of `register`.
- new `server_tick` and `server_stopping`, both ending in `logging::write_down(host)`.

Then look at the mod's own 20 log calls (`grep -rn "log::" mods/oxidized_shards/hooks/src`). A line that a tick or a drawn frame would repeat (cage.rs, cage_look.rs, crystal.rs, forge.rs are the likely ones) must be written once per cause, not each time. Read the doc of `logging.rs` first: if it already drops repeats, say so in the report and add nothing. Do not lower a line's level, remove a line, or touch the allowed-warnings list.

Done: `cargo` tests of the hooks crate pass, and a unit test covers any once-only rule you add. No version edits, no content changes, no game build (the conductor does that).

## Comments

### 2026-12-29T08:52:12Z · @hook-engineer

[hook-engineer] done: The mod registers rekkit_hooks::logging and writes its lines to the game's log each server tick and at server stop; the three lines a cage's waves could repeat are written once per mob kind.
Files: mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/src/told.rs, mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/spawned_mobs.rs
STATUS: done
HOOKS: register -> logging::register() first; server_tick and server_stopping -> logging::write_down(host).
REPEATS: logging.rs does not drop repeats (it only keeps the newest 500 waiting lines), so told.rs (new, unit-tested) remembers the causes a line was written for, until the game closes. Used for 3 of the 20 log calls: cage.rs 'there is no mob', spawned_mobs.rs 'was not marked' and 'may despawn', each once per mob kind. A later failure of the same kind with a different error is therefore not written.
LEFT AS THEY WERE: cage_look.rs keeps a failed layer as None, so it is told once per layer already; forge.rs warns only when the recipes are read again after a data load; crystal.rs and the other register lines run once; settings.rs runs per config load; collection.rs and shard.rs run per kill or click, not per tick. No level lowered, no line removed.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo test 62 passed; clippy -D warnings clean; rustfmt clean. Not seen in a running game: no test covers the lines arriving in the game's log, which is the conductor's build to confirm.

## Resolution

### 2026-12-29T08:52:13Z · @conductor

The mod registers rekkit_hooks::logging and writes its lines to the game's log each server tick and at server stop; the three lines a cage's waves could repeat are written once per mob kind.
