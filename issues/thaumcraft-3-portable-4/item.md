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

# thaumrust_3: portable hole must count warded blocks when allow_warded_stone is off

Java ItemPortableHole.java:72-80 asks the hardness, which is 10 (BlockWarded.java:20) or 5 (BlockCosmeticOpaque.java:107) with the option off, so it charges through them; ours (hooks/src/glue/blocks/portable_hole.rs:38) reads the fixed -1 and stops counting.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
