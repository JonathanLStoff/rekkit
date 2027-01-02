---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-5
---

# Fleet reports from a worktree: the Write tool refuses the main checkout's target/fleet/inbox

make fleet-task tells a subagent in a worktree to write its report to the main checkout, but worktree isolation refuses that path and points to the worktree's own target/fleet/inbox.
