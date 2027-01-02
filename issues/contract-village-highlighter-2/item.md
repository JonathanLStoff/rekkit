---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract village_highlighter: the plot is not in the village it places

`place structure village_plains` builds on the ground, some 35 blocks under the plot at y 100, and a section counts only next to an occupied bed, job or bell. A bed and a villager on the plot, and 400 ticks, make it pass.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

The scenario makes its own village (bed, villager, 400 ticks); passes (rs2).
