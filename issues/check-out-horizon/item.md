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

# Check out horizon/ in the obsidian_pressure_plates worktree, then build its hooks crate and commit hooks/Cargo.lock

The worktree's horizon/ is empty, so no hooks crate can build there. Submodule changes are reserved for a person by the guard. Until this is done the empty Hooks impl is uncompiled and later hook tickets cannot be checked.

## Resolution

### 2026-12-28T15:59:45Z · @conductor

Not needed: make hooks-cargo builds and tests a hooks crate from a worktree against the main checkout's horizon/.
