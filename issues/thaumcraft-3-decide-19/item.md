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

# thaumrust_3: decide whether a plate's guests may work a door

Java BlockArcaneDoor.java:259,274,284 lets only the plate's owner match (its access list keeps the digit that the door's names have lost); ours, src/warding.rs:205-209, counts guests as well and tests expect it. Follow the original, or note it as a wanted difference.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
