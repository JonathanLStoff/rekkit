---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
closed: 2026-12-29
closed_by: conductor
commits:
- hash: f59bfcd6
  summary: a hooks crate may use the game's crates too
---

# package_hooks.py leaves out a hooks crate's own crates.io dependencies (png)

## Description

## Resolution

### 2026-12-29T06:26:43Z · @conductor

The packager now passes the crate on; the native build with png succeeds and was played.
