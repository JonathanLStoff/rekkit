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

# thaumrust_3: Repair enchantment mends gear in the whole pack, the original only hotbar and armour

EventHandler.java:224-240 loops over qw.h() (hotbar size, 9) main slots and the 4 armour slots; hooks/src/glue/items/worn.rs:174-215 mends in every slot, so stored gear drains vis from the nearest node.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
