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

# gravity_gun: add part other's keys to items-model-simple, items-model-fancy, items-held-pose and items-model-choice

They need the model box data, the client settings and the equip sound, whose ticket keys did not exist yet; without the order they could be dispatched too early.

## Resolution

### 2026-12-28T15:22:50Z · @conductor

other-* keys added to the items tickets; part other writes those tickets.
