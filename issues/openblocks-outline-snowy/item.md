---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks outline: snowy biomes count as rain for the glider

The outline's thermal section says noise -0.5 'where precipitation is Rain'. Java: getNoise tests the biome's int rainfall > 0 (EntityHangGlider.java 201 and 210), which snowy biomes have too. The port counts rain and snow.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Checked in EntityHangGlider 201-210 (rainfall above 0): outline corrected, snow counts.
