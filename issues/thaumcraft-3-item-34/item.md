---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- item
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: item tallow_golem_worker

Differs from the original (scenario), for test-smith:
- scenario 'tallow_golem_worker goes on a crucible and on an arcane alembic (ItemGolemPlacer:121-125) [b]' (level 4) is a placeholder: it right-clicks [0, 0, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about is only placed on a crucible or alembic, else says so

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:11Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
