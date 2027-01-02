---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Format spawned_mobs.rs; allow unused code while the hooks land

Three small things, so that `make agent-gate MOD=oxidized_shards` says something about each later ticket's own work:

1. Run `rustfmt --edition 2024` on mods/oxidized_shards/hooks/src/spawned_mobs.rs. No other change in that file.
2. In mods/oxidized_shards/hooks/src/lib.rs, at the top of the crate, add `#![allow(dead_code)]` with a comment: modules land one ticket at a time, and the functions that later tickets call have no caller yet; a step 4 ticket takes this line out.
3. If an `#[expect(dead_code)]` then fails as unfulfilled, leave it out of this ticket and say so in the report.

Files: mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/src/spawned_mobs.rs
Done when: `make agent-gate MOD=oxidized_shards` passes.

## Comments

### 2026-12-28T17:22:32Z · @hook-engineer

[hook-engineer] done: Added #![allow(dead_code)] with its comment to lib.rs; spawned_mobs.rs was already formatted, so rustfmt changed nothing. check-mods and agent-gate pass.
Files: mods/oxidized_shards/hooks/src/lib.rs
STATUS: done
HOOKS: none added or changed
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass.
spawned_mobs.rs: rustfmt --edition 2024 made no diff against HEAD, and --check is clean.
expect(dead_code): the only one is on settings.rs between_tiers; the gate passes with it in place, so it was left alone.
Cargo.lock: mods/oxidized_shards/hooks/Cargo.lock had no diff before I ran the checks and has one after: the oxidized_shards package version went from 0.1.3 to 0.1.4. I did not edit it and left it as it is; see the follow_up. The gate was not run before the edit, so whether it failed then is unknown.

## Resolution

### 2026-12-28T17:22:32Z · @conductor

Added #![allow(dead_code)] with its comment to lib.rs; spawned_mobs.rs was already formatted, so rustfmt changed nothing. check-mods and agent-gate pass.
