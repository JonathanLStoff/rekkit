---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# Decide shower fillFromSide cap (Java Math.max makes 50 a floor)

Original pulls whole free space; name suggests 50 mB.

## Resolution

### 2026-12-30T23:01:00Z · @conductor

The port fills its whole free space (xpshower.rs, SIZE - had), which is what the Java does with Math.max; nothing to decide.
