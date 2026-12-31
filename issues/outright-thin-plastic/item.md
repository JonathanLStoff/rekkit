---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: harness scenario for the arcane levitator's faces (torch refused on top, accepted on a side)

The fix is a collision shape whose support was only reasoned from horizon's block_support.rs. A scenario would confirm it in the game, and that walking over the 0.001 dip is not felt.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Scenario added to arcane_levitator; passes.
