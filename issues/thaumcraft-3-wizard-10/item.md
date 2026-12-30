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

# thaumrust_3: a wizard can draw the same offer again when he levels up

glue/worldgen/villager.rs uses the one set thaumrust_3:wizard at all five levels, and the engine draws each level on its own (merchant.rs offers_from_set removes a drawn offer only within one draw). A wizard can so hold the same offer twice, and never more than five offers, where the original's list has nine kinds. Decide whether to accept it or add offers in code.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-trades-2.
