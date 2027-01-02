---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-2-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: decide whether shift-click moves stone bricks into the soul forge

ContainerSoulForge#b sends whatever a vanilla furnace smelts to the input. In 1.4.7 that excluded stone bricks, and the spec says they are not moved in; today's furnace smelts stone bricks into cracked ones, so the same rule would move them. The spec contradicts itself here and no scenario tests it.

## Comments

### 2026-12-28T16:05:12Z · @conductor

Decided: keep the original's behaviour. Shift-click does not move stone bricks into the soul forge. The rule 'whatever a furnace smelts goes to the input' is kept, minus stone bricks, which today's furnace smelts and 1.4.7's did not. The spec and contract stay as they are; block_entities-forge-hooks implements it.
