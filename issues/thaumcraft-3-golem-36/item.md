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

# thaumrust_3: a golem picked up with a casting wand must drop its inventory and carried stack

Java EntityGolemBase#x:371-383, called by ItemWandCasting:128, drops both. Ours (hooks/src/glue/items/casting_wand.rs:483-503) only discards the golem, and no removal hook drops the load, so the items are lost. Needs a scenario: give a golem a load, use the wand, count the items.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
