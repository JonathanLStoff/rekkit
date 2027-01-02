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

# thaumrust_3: Hoe of Growth may need several uses where the original grows a crop or sapling at once

Java Utils:54-82 calls the plant's grow methods directly for 5 wear; ours tools.rs:619 uses the engine's bone meal. First confirm what level.bone_meal does, then decide whether to keep today's bone meal.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.
