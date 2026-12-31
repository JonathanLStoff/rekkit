---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: slice nitor's block texture nitor_all (ss_core.png#161)

models/block/nitor.json names thaumrust_3:block/nitor_all as its particle (break particles); BlockNitor:23-25 returns 161. The png does not exist and asset-map.json has only the item sprite. check-mods does not report it.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
