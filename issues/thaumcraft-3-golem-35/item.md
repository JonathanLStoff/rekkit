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

# thaumrust_3: a golem picked up with the casting wand must drop its inventory and carried stack

ItemWandCasting:126-128 calls EntityGolemBase#x (371-383), which drops both. casting_wand.rs:483-503 drops only the placer and discards the golem. Confirm in the game first, then add a scenario: a golem carrying a stack, taken with the wand.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
