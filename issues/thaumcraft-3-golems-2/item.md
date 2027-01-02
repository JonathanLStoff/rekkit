---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems play the footstep of the block under them

EntityGolemBase, EntityGolemWorker and EntityGolemWood show no step sound of their own, so the original should use the block's (inferred from those members, vanilla's method not read). The entity_type sounds.step key takes one fixed sound or none, and leaving it out keeps the zombie's shuffle, so it is set to none and golems walk silently. A native hook must play the block's step sound.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket ent-golem-goals (its text names this issue).
