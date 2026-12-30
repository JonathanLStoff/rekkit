---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: contract-check cannot find gravigun/items.png for either gun's icon

Blocks this ticket's done condition. The zip named in mods/gravity_gun/asset-map.json exists in the worktree. Someone who may open it should list its entries and compare the path with 'gravigun/items.png', then fix the asset-map path or the checker.

## Resolution

### 2026-12-28T17:30:11Z · @conductor

Solved: asset-map.json now names source_archives; contract-check reads the icons.
