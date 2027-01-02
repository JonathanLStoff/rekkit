---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates-5
closed: 2026-12-28
closed_by: conductor
---

# Fleet reports from a worktree: the Write tool refuses the main checkout's target/fleet/inbox

make fleet-task tells a subagent in a worktree to write its report to the main checkout, but worktree isolation refuses that path and points to the worktree's own target/fleet/inbox.

## Resolution

### 2026-12-28T15:59:45Z · @conductor

Duplicate of fleet-reports-worktree (the same report filed twice).
