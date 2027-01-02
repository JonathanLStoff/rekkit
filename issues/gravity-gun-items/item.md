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

# gravity_gun: items tickets fail tickets-check

items.json builds recipes, held_gun, sounds, gun_model_simple and gun_model_fancy without the two test-smith tickets each needs. If that is solved by renaming or removing items-model-choice, blocks-look's `after` must follow.

## Resolution

### 2026-12-28T15:22:50Z · @conductor

Ten test tickets added; the check has no items problem left but sounds, which part other writes.
