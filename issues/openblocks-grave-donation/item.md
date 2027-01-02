---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: grave, donation station, paint mixer and cannon have their textures left-right reversed

## Description

## Resolution

### 2026-12-31T10:17:01Z · @conductor

Repaired in 9cb604b9e. The Java sets the mirror flag after addBox in all four models (read by the lead). Photos from three sides and in a slot (fz5e); four looked at by the lead, the mixer's bar begins with red on the left.
