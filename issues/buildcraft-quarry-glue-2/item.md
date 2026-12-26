---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: quarry glue must supply the chunk depth and report a missing loader

Around::chunk_depth must return ForgeChunkManager's max list depth (not read) or None when no chunk loader is left; the glue must report once and stop when Quarry::alive is false.

## Comments

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
