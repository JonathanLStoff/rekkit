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

# thaumrust_3: portable hole ends its count at warded blocks when allow_warded_stone is off

Java BlockWarded.java:20 and BlockCosmeticOpaque.java:107 give them ordinary hardness then, so ItemPortableHole.java:73-80 charges through them; hooks/src/glue/blocks/portable_hole.rs:38 reads the fixed hardness of -1.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
