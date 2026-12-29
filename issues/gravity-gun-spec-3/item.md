---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: spec 2.10 and the entities part say the block in flight has no shadow

RenderBlock sets shadow radius 0.5; EntityBlock#R returning 0 is the shadow's height offset. Deferred, as Horizon casts none for declared general entities.

## Resolution

### 2026-12-28T15:30:55Z · @conductor

Duplicate of gravity-gun-spec-2.
