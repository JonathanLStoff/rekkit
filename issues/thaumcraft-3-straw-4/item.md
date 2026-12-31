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

# thaumrust_3: straw golem with the intelligence core should replant other mods' crops

AIHarvestCrop.java:123-156 replants any plantable of the harvested block; harvest.rs:82-94 has a fixed list of eight vanilla crops.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
