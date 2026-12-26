---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: the glue must apply the oil and spring Places in order and read the terrain through Terrain::kind_at

oil() and spring() return the writes in the original's order and depend on the chunk's own earlier writes, so the glue must apply them sequentially before the next chunk reads the world.

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
