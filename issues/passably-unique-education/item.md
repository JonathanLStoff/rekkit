---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract or harness: expect_slot with an item id without namespace never matches

magic_mirror.json lines 525 and 532 expect "magic_mirror" and the slot holds "thaumrust_3:magic_mirror"; hand mirror scenarios fail the same way on "magic_hand_mirror". Either the contract needs the full id or the harness should add the mod's namespace.

## Resolution

### 2026-12-29T04:09:49Z · @conductor

Fixed: the contracts' expect_slot ids now have their namespace.
