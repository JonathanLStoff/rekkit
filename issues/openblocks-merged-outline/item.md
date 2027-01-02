---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: the merged outline has entity id luggage (EntityLuggage) and this part uses luggage_mob; rename one

two kinds share the id luggage (item and entity), so the contract names would clash; the map writer's entity entry should become luggage_mob

## Resolution

### 2026-12-29T23:08:00Z · @issuectl

Done: the entity is luggage_mob.
