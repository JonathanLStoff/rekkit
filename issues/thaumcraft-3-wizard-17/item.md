---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a wizard whose last offer is used up when the refill is lost can never refill

The refill only starts with a trade of his last offer. If the chunk unloads or the game closes within 40 ticks of the trade that used it up, or he was saved that way before tc3-fix-wizard, nothing starts it again. I believe 1.4.7 had the same flaw (its timer was not saved, from memory), so a person should decide: keep it, or start the timer in villager::joined when his last offer is used up.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
