---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks contract cursor: the setting is cursor.cursorMaxDistance, and it is read only at the start

The scenario sets gadgets.cursorDistanceLimit, which is no key (Config.java 244: category cursor, name cursorMaxDistance), so the step fails. Line 244 also has no @OnLineModifiable, so a change in a running game has no effect.

## Resolution

### 2026-12-30T02:49:02Z · @conductor

Corrected in the contract (cursor.cursorMaxDistance); the key becomes live.
