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

# horizon: a general entity cannot be moved within its level

EntityRef::teleport_to and move_by do nothing for Target::General yet answer true (place_teleport_in_level), entity_move_self refuses it, and its velocity is never applied. Found by the earlier agent; the first was seen again now.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
