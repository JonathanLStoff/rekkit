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

# thaumrust_3: the wood golem does not gather magic items (EntitySpecialItem)

AIGotoItemEntity#a:59-75 and AIPickupItemEntity#a:37-47, #c:88-103 also take an EntitySpecialItem. Its stack is in the private attachment HELD of glue/entities/special_items.rs, a file this ticket does not own. It needs two pub functions there: the stack of a magic or following item once its pickup delay is under 5 (None otherwise), and one that sets what is left (update HELD and SHOWN, discard at 0). Then use them in dropped() and take_nearby() of glue/entities/golems/gather.rs.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-golem-loose.
