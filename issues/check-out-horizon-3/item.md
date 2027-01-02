---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# Check out the horizon submodule in the soul-shards worktree and run the soul_shards hooks tests

horizon/crates/horizon-mod-api is missing in .claude/worktrees/soul-shards-7c1345, so no hooks crate can build there. A person must do it (submodule changes are guarded). It blocks this ticket's last check and every later hooks ticket.

## Comments

### 2026-12-28T16:37:42Z · @conductor

Done: not needed: make hooks-cargo builds a worktree hooks crate against the main checkout engine; passes for soul_shards.
