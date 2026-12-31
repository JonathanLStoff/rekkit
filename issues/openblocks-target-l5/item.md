---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks target: L5 says strength is saved and synced, the Java does not

TileEntityTarget only syncs SyncableBoolean active; strength is a plain int reset by the 10 tick hold and no NBT write exists in the class. Spec line for target L5 should say enabled state and rotation only.

## Resolution

### 2026-12-30T00:42:35Z · @conductor

Corrected in redstone.features.json: the strength is neither saved nor sent. Decision 10.
