---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# harness: a sneak step for 'sneak + right-click opens the screen'

No scenario step sneaks while it clicks, so the screen attribute (BlockBigButton/TileEntityBigButton#onBlockActivated, sneak branch) is untested.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

Exists: key shift down, the click, key shift up, as other mods' contracts do. In planning/mods/openblocks.steps.md.
