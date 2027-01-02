---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: 28 textures named by models are missing

make check-mods MOD=thaumrust_3 COMPLETE=1 fails on block/infernal_furnace_*.png (25), block/empty_space_all.png, item/alumentum.png and item/iron_golem_guardian.png. contract-check OWNER=asset-smith does not report them.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
