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

EntityBlock#R returns 0, which by the 1.4.7 names I know is the shadow's height offset; the radius is RenderBlock's d = 0.5. The names were not checked against a decompiled client. blocks.md has it right; the two lines need correcting.

## Resolution

### 2026-12-28T15:37:05Z · @conductor

Shadow radius 0.5, deferred: horizon-declared-general.
