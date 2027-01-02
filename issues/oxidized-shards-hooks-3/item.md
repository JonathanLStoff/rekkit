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

# oxidized_shards hooks: spawn slimes and magma cubes at the size that was tested

run_wave draws a box with box_of but spawned_mobs::spawn is not told the size. Get it from spawn_rules::slime_size(kind, width), set it on the mob, and return it from Spot's Place::slime_size. Until then the default 1 lets big slimes through on peaceful.

## Resolution

### 2026-12-28T19:43:34Z · @conductor

Part of oxidized-shards-fix-cage-hooks, details noted there.
