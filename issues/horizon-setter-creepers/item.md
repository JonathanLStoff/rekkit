---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: setter for a creeper's powered (charged) flag, for prank creepers

DummyCreepersFlimFlam sets DataWatcher index 17 to 1; no engine hook found (searched powered, charged, lightning; only creeper_power, a listener)

## Resolution

### 2026-12-29T22:54:43Z · @issuectl

Not a gap: entity_merge_nbt or summon writes the creeper's powered flag and the sheep's Color.
