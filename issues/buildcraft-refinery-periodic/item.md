---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: refinery periodic network sync timer (2 * BuildRustCore.updateFactor)

TileRefinery.g sends an update on this timer; updateFactor was not read, so the glue has no sync tick yet

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: updateFactor is 10, so every 20 ticks at most; the engine sends its own block entity updates.
