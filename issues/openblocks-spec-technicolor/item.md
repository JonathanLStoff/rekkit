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

# openblocks spec: technicolor glasses in chests have weight 2 and count 1

Config.java line 684; the spec and the ticket say min 1, max 2, weight 1.

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Config.java 684 (1, 1, 2): one item, weight 2. Outline corrected.
