---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: confirm the experience for a cluster's two ingots (1 or 2)

Config:612-613 and 2880-3049 pass 1.0F and the spec says 1 xp, so the scenarios expect 1 point per cluster. From memory, not checked in source, the 1.4.7 furnace output slot gives experience per item taken, which could make it 2 for two ingots, and Forge's per-metadata lookup may differ too. The vanilla/Forge 1.4.7 code should settle it; both contracts may share the same reading.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
