---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-4
labels:
- step:4
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-soul-7', '@soul-shards-filled']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Take out the unused-code allowance

Take `#![allow(dead_code)]` out of mods/oxidized_shards/hooks/src/lib.rs, now that every module has landed, and every `#[expect(dead_code)]` in the hooks crate. Whatever clippy then calls unused is either wired up, when the spec says something should call it (say which in the report: an uncalled function can be a missing feature), or removed.

Files: mods/oxidized_shards/hooks/src/lib.rs
Done when: `make agent-gate MOD=oxidized_shards` passes with no dead_code attribute left in mods/oxidized_shards/hooks/src.

## Comments

### 2026-12-28T18:52:56Z · @hook-engineer

[hook-engineer] done: Removed the crate-wide dead_code allowance from the oxidized_shards hooks; clippy finds nothing unused, so nothing had to be wired up or removed.
Files: mods/oxidized_shards/hooks/src/lib.rs
STATUS: done
HOOKS: none added or changed. lib.rs lost #![allow(dead_code)] and its comment; there were no #[expect(dead_code)] attributes in hooks/src.
UNUSED CODE: none. Clippy with -D warnings is clean both with and without --all-targets, so no function is kept alive only by tests. Checked that the lint is live: a temporary unused function in lib.rs failed both clippy and agent-gate, and was then removed.
LIMIT: this shows no code is unused, not that each behaviour works in the game.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass

## Resolution

### 2026-12-28T18:52:57Z · @conductor

Removed the crate-wide dead_code allowance from the oxidized_shards hooks; clippy finds nothing unused, so nothing had to be wired up or removed.
