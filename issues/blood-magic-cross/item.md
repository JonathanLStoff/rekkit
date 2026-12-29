---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: cross-dimension links refused silently

Java resolves the other world with DimensionManager.getWorld(dimensionId); the port only sees the current level, so a link to another dimension never casts or spell-tables.
