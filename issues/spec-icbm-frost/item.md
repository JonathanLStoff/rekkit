---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# spec: rustbm Frost Bite water vs burning wording

planning spec blasts_basic says 'if the entity is burning (isBurning)' but its attribute line and the ticket say 'in water'. The port follows water (entity_is_in_water, no rain). Java calls af() (likely isWet, which includes rain), so the spec should name which it is.
