---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-4
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards hooks: compile and test the hooks crate after the parity corrections

horizon/ is not checked out in this worktree, so the changed tooltip call and the extended Place trait were never compiled against the hooks. Run cargo test and clippy on mods/oxidized_shards/hooks where the submodule exists.

## Resolution

### 2026-12-28T19:57:56Z · @conductor

make hooks-cargo compiles and tests it (agent-gate does too).
