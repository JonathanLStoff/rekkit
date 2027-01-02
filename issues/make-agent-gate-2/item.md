---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# make agent-gate fails in a worktree for a mod with hooks/

## Description

## Resolution

### 2026-12-31T20:13:23Z · @conductor

guard.py: hooks crates of a worktree are checked by hooks_steps through scripts/hooks_cargo.py, with --locked; agent-gate exits 0.
