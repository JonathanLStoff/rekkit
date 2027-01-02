---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# outline openblocks: id:<blockId>:action rules have no handling in the Java

ElevatorBlockRules.java:40-56 has no case for them, so such an entry is an unknown block; the port warns and skips it.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

The outline says so now: id:<blockId>:action has no handling in the Java and counts as an unknown block; the port warns and skips it.
