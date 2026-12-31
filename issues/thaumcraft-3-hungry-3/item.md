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

# thaumrust_3: the hungry chest takes a whole stack even if the item could not be discarded

hooks/src/glue/blocks/hungry_chest.rs eat(): when nothing is left over it calls entity.discard() and ignores the answer, then fills the slots. A refusal would double the items, which the comment above it says must not happen. The furnace and the crucible check the answer. Found by reading, not seen in the game.

## Resolution

### 2026-12-28T20:24:18Z · @conductor

Now in ticket tc3-loose-3.
