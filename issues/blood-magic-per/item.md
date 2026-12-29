---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: blood-magic-3
closed: 2026-12-28
---

# blood_magic: per-effect cost table (spell/cost.rs) not ported

total_cost returns None for any chain with effects; section 3 gives the per-effect formulas (getCostOfEffect, CSE* classes).
