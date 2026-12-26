---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: glue must enter the next pipe through side.opposite() and call ItemPipe::reverse for inventory leftovers

Out::Leave carries the item and its far face; the glue owns the neighbour lookup and the inventory insert.

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
