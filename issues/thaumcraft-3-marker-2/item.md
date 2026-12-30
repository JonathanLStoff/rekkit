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

# thaumrust_3: marker::stone_slot_color's `carrying` argument means 'has a filter', not 'carries something'

mods/thaumrust_3/src/marker.rs:333-339 documents the flag as 'the golem carries something'. In Java it is hasSomething(), which is EntityGolemBase#hasSomething:310-312 -> InventoryMob#hasSomething:225-233: the filter inventory is not empty (used in AIGotoProvideInvAdv#a:32-33 and Utils#getMarkedContainerAdjacentToEntityAdvStone:447). A caller that passes golem.carried.is_some() would let an unfiltered golem's uncoloured slots deliver to any marker while other slots have a colour. Rename the argument and fix the comment; golems/supply.rs::delivery_colors already passes the right value, so callers can use that instead.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket ent-golem-stone.
