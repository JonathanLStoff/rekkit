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

# thaumrust_3: decide whether a pressure plate's guests work an arcane door

Java BlockArcaneDoor.java:259,274,284 compares names without the access digit to a list with it (ItemKey.java:94), so only the plate's owner counts; ours (src/warding.rs:205-209, src/arcane_door.rs:32-41) counts guests too. Either match the original or note the choice in the spec.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
