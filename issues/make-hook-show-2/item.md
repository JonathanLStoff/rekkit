---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# make hook-show cuts multi-line signatures and does not show argument or result types

For level_clip_typed, level_ray_trace_entities and level_entities_in it stops after the third line of the declaration, and it knows no types (ClipHit, CollisionContext, ClipOutcome). The rules forbid grepping horizon/ or guessing, so an agent cannot get the signature by the allowed way.

## Resolution

### 2026-12-28T17:31:58Z · @conductor

Whole signatures (142 were cut at [f64; 3]), and hook-show NAME=<Type> prints a type.
