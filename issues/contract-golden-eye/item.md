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

# contract golden_eye and golden_eye_entity: SpawningItem stands in another place

The engine keeps it under "horizon:attachments".openblocks.golden_eye.value; the "ee3 fix" scenarios have it.

## Resolution

### 2026-12-31T02:49:23Z · @conductor

Corrected in 3414e5ed9: all four scenarios with SpawningItem write it under horizon:attachments.
