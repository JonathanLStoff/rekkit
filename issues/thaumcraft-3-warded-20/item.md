---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: warded_jar glue must drop the empty or filled jar

The loot table is empty on purpose (BlockJar#getBlockDropped:85-87). hooks/src/glue/blocks/warded_jar.rs registers nothing yet, so a mined warded jar drops nothing until its ticket fills it (BlockJar:51-64).

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket it-jar-item.
